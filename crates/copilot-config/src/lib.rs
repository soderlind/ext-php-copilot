//! Config translation module: turns the options passed from PHP (native arrays,
//! or JSON strings on the deprecated path) into `github-copilot-sdk` configuration. Deliberately free of PHP/ext-php-rs so it
//! can be tested with plain `cargo test -p copilot-config`.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

use github_copilot_sdk::types::{
    Attachment, CustomAgentConfig, DefaultAgentConfig, DeliveryMode, InfiniteSessionConfig,
    MessageOptions, ProviderConfig, ResumeSessionConfig, SessionConfig, SessionId, SetModelOptions,
};
use github_copilot_sdk::{
    CliProgram, ClientOptions, LogLevel, OtelExporterType, TelemetryConfig, Transport,
};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError(String);

impl ConfigError {
    fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ConfigError {}

pub type Result<T> = std::result::Result<T, ConfigError>;

/// Options as received from PHP: absent, a JSON string, or an already-decoded value.
#[derive(Debug, Clone, PartialEq)]
pub enum Input<'a> {
    None,
    Json(&'a str),
    Value(Value),
}

impl<'a> From<Option<&'a str>> for Input<'a> {
    fn from(input: Option<&'a str>) -> Self {
        input.map_or(Self::None, Self::Json)
    }
}

impl From<Option<Value>> for Input<'_> {
    fn from(input: Option<Value>) -> Self {
        input.map_or(Self::None, Self::Value)
    }
}

impl From<Value> for Input<'_> {
    fn from(input: Value) -> Self {
        Self::Value(input)
    }
}

pub fn client_options<'a>(input: impl Into<Input<'a>>) -> Result<ClientOptions> {
    let o = Options::parse(input.into())?;
    let mut options = ClientOptions::new();

    if let Some(path) = o.string("programPath")? {
        options = options.with_program(CliProgram::Path(PathBuf::from(path)));
    }
    if let Some(cwd) = o.string("cwd")? {
        options = options.with_cwd(PathBuf::from(cwd));
    }
    if let Some(args) = o.strings("prefixArgs")? {
        options = options.with_prefix_args(args.into_iter().map(OsString::from));
    }
    if let Some(args) = o.strings("extraArgs")? {
        options = options.with_extra_args(args);
    }
    if let Some(env) = o.string_map("env")? {
        options = options.with_env(
            env.into_iter()
                .map(|(key, value)| (OsString::from(key), OsString::from(value))),
        );
    }
    if let Some(names) = o.strings("envRemove")? {
        options = options.with_env_remove(names.into_iter().map(OsString::from));
    }
    if let Some(token) = o.string("githubToken")? {
        options = options.with_github_token(token);
    }
    if let Some(use_logged_in) = o.bool("useLoggedInUser")? {
        options = options.with_use_logged_in_user(use_logged_in);
    }
    if let Some(level) = o.string("logLevel")? {
        options = options.with_log_level(parse_log_level(&level)?);
    }
    if let Some(seconds) = o.u64("sessionIdleTimeoutSeconds")? {
        options = options.with_session_idle_timeout_seconds(seconds);
    }
    if let Some(home) = o.string("copilotHome")? {
        options = options.with_base_directory(PathBuf::from(home));
    }
    // The SDK marks v1 remote sessions as temporary but offers no replacement yet.
    #[allow(deprecated)]
    if let Some(remote) = o.bool("remote")? {
        options = options.with_enable_remote_sessions(remote);
    }
    if let Some(transport) = o.object("transport")? {
        options = options.with_transport(parse_transport(&transport)?);
    }
    if let Some(telemetry) = o.object("telemetry")?
        && let Some(config) = parse_telemetry(&telemetry)?
    {
        options = options.with_telemetry(config);
    }

    Ok(options)
}

pub fn session_config<'a>(input: impl Into<Input<'a>>) -> Result<SessionConfig> {
    let o = Options::parse(input.into())?;
    let mut config = SessionConfig::default();

    if let Some(session_id) = o.string("sessionId")? {
        config = config.with_session_id(SessionId::from(session_id));
    }
    if let Some(model) = o.string("model")? {
        config = config.with_model(model);
    }

    apply_session_fields(config, &o)
}

pub fn resume_config<'a>(
    session_id: String,
    input: impl Into<Input<'a>>,
) -> Result<ResumeSessionConfig> {
    let o = Options::parse(input.into())?;

    apply_resume_fields(ResumeSessionConfig::new(SessionId::from(session_id)), &o)
}

pub fn message_options<'a>(prompt: String, input: impl Into<Input<'a>>) -> Result<MessageOptions> {
    let o = Options::parse(input.into())?;
    let mut options = MessageOptions::new(prompt);

    if let Some(mode) = o.string("mode")? {
        let mode: DeliveryMode = serde_json::from_value(Value::String(mode))
            .map_err(|error| ConfigError::new(format!("mode: {error}")))?;
        options = options.with_mode(mode);
    }
    if let Some(timeout) = o.u64("timeoutSeconds")? {
        options = options.with_wait_timeout(Duration::from_secs(timeout));
    }
    if let Some(timeout) = o.u64("timeoutMs")? {
        options = options.with_wait_timeout(Duration::from_millis(timeout));
    }
    if let Some(attachments) = o.deserialize::<Vec<Attachment>>("attachments")? {
        options = options.with_attachments(attachments);
    }
    if let Some(headers) = o.string_map("requestHeaders")? {
        options = options.with_request_headers(headers);
    }
    if let Some(traceparent) = o.string("traceparent")? {
        options = options.with_traceparent(traceparent);
    }
    if let Some(tracestate) = o.string("tracestate")? {
        options = options.with_tracestate(tracestate);
    }

    Ok(options)
}

pub fn set_model_options<'a>(input: impl Into<Input<'a>>) -> Result<Option<SetModelOptions>> {
    let o = Options::parse(input.into())?;
    let mut options = SetModelOptions::default();
    let mut any = false;

    if let Some(effort) = o.string("reasoningEffort")? {
        options = options.with_reasoning_effort(effort);
        any = true;
    }
    // ReasoningSummary is not re-exported by the SDK, so the field's type is inferred.
    if let Some(summary) = o.one_of("reasoningSummary", &["none", "concise", "detailed"])? {
        options.reasoning_summary = Some(sdk_enum(summary)?);
        any = true;
    }
    if let Some(tier) = o.one_of("contextTier", &["default", "long_context"])? {
        options.context_tier = Some(sdk_enum(tier)?);
        any = true;
    }
    if let Some(capabilities) = o.get("modelCapabilities") {
        options.model_capabilities = Some(model_capabilities(capabilities.clone())?);
        any = true;
    }

    let auto_tier = o.string("autoTier")?;
    let fusion_tier = o.one_of("fusionTier", &["standard", "high", "max"])?;
    let reset_auto_tier = o.bool("resetAutoTier")?.unwrap_or(false);
    if usize::from(auto_tier.is_some())
        + usize::from(fusion_tier.is_some())
        + usize::from(reset_auto_tier)
        > 1
    {
        return Err(ConfigError::new(
            "autoTier, fusionTier and resetAutoTier cannot be combined",
        ));
    }
    if let Some(tier) = auto_tier {
        if tier.is_empty() {
            return Err(ConfigError::new("autoTier must not be empty"));
        }
        options = options.with_auto_tier(sdk_enum(tier)?);
        any = true;
    } else if let Some(tier) = fusion_tier {
        options = options.with_fusion_tier(sdk_enum(tier)?);
        any = true;
    } else if reset_auto_tier {
        options = options.with_reset_auto_tier();
        any = true;
    }

    Ok(any.then_some(options))
}

/// Converts an already-validated string into an SDK enum through its serde form.
fn sdk_enum<T: DeserializeOwned>(value: String) -> Result<T> {
    serde_json::from_value(Value::String(value))
        .map_err(|error| ConfigError::new(error.to_string()))
}

/// Parses `modelCapabilities`, turning nested empty PHP arrays into objects and
/// validating `adaptive_thinking`, which the SDK enum would map to `Unknown`.
fn model_capabilities<T: DeserializeOwned>(mut value: Value) -> Result<T> {
    const KEY: &str = "modelCapabilities";
    empty_array_to_object(&mut value);
    let root = value
        .as_object_mut()
        .ok_or_else(|| wrong_type(KEY, "an object"))?;

    for section in ["supports", "limits"] {
        if let Some(inner) = root.get_mut(section) {
            empty_array_to_object(inner);
            if section == "limits"
                && let Some(vision) = inner.get_mut("vision")
            {
                empty_array_to_object(vision);
            }
        }
    }

    const ADAPTIVE: [&str; 4] = ["unsupported", "optional", "required", "adaptive_only"];
    if let Some(adaptive) = root
        .get("supports")
        .and_then(|supports| supports.get("adaptive_thinking"))
        .filter(|adaptive| !adaptive.is_null())
        && !adaptive.as_str().is_some_and(|a| ADAPTIVE.contains(&a))
    {
        return Err(ConfigError::new(format!(
            "{KEY}.supports.adaptive_thinking must be one of: {}",
            ADAPTIVE.join(", ")
        )));
    }

    serde_json::from_value(value).map_err(|error| ConfigError::new(format!("{KEY}: {error}")))
}

fn empty_array_to_object(value: &mut Value) {
    if matches!(value, Value::Array(items) if items.is_empty()) {
        *value = Value::Object(Map::new());
    }
}

/// One field table for both create and resume: the SDK exposes identical
/// builders on `SessionConfig` and `ResumeSessionConfig` but no shared trait.
macro_rules! session_fields {
    ($name:ident, $config:ty) => {
        fn $name(mut config: $config, o: &Options) -> Result<$config> {
            if let Some(v) = o.string("clientName")? {
                config = config.with_client_name(v);
            }
            if let Some(v) = o.string("reasoningEffort")? {
                config = config.with_reasoning_effort(v);
            }
            if let Some(v) = o.string("contextTier")? {
                config = config.with_context_tier(v);
            }
            if let Some(v) = o.bool("streaming")? {
                config = config.with_streaming(v);
            }
            if let Some(v) = o.deserialize("systemMessage")? {
                config = config.with_system_message(v);
            }
            if let Some(v) = o.strings("availableTools")? {
                config = config.with_available_tools(v);
            }
            if let Some(v) = o.strings("excludedTools")? {
                config = config.with_excluded_tools(v);
            }
            if let Some(v) = o.deserialize("mcpServers")? {
                config = config.with_mcp_servers(v);
            }
            if let Some(v) = o.bool("enableConfigDiscovery")? {
                config = config.with_enable_config_discovery(v);
            }
            if let Some(v) = o.strings("skillDirectories")? {
                config = config.with_skill_directories(v.into_iter().map(PathBuf::from));
            }
            if let Some(v) = o.strings("instructionDirectories")? {
                config = config.with_instruction_directories(v.into_iter().map(PathBuf::from));
            }
            if let Some(v) = o.strings("disabledSkills")? {
                config = config.with_disabled_skills(v);
            }
            if let Some(v) = o.deserialize::<Vec<CustomAgentConfig>>("customAgents")? {
                config = config.with_custom_agents(v);
            }
            if let Some(v) = o.deserialize::<DefaultAgentConfig>("defaultAgent")? {
                config = config.with_default_agent(v);
            }
            if let Some(v) = o.string("agent")? {
                config = config.with_agent(v);
            }
            if let Some(v) = o.deserialize::<InfiniteSessionConfig>("infiniteSessions")? {
                config = config.with_infinite_sessions(v);
            }
            if let Some(v) = o.deserialize::<ProviderConfig>("provider")? {
                config = config.with_provider(v);
            }
            if let Some(v) = o.bool("enableSessionTelemetry")? {
                config = config.with_enable_session_telemetry(v);
            }
            if let Some(v) = o.string("configDir")? {
                config = config.with_config_directory(PathBuf::from(v));
            }
            if let Some(v) = o.string("workingDirectory")? {
                config = config.with_working_directory(PathBuf::from(v));
            }
            if let Some(v) = o.first_string(&["gitHubToken", "githubToken"])? {
                config = config.with_github_token(v);
            }
            if let Some(v) = o.bool("includeSubAgentStreamingEvents")? {
                config = config.with_include_sub_agent_streaming_events(v);
            }

            Ok(match o.string("permissionPolicy")?.as_deref() {
                Some("approve_all") | Some("approveAll") => config.approve_all_permissions(),
                Some("deny_all") | Some("denyAll") | None => config.deny_all_permissions(),
                Some(other) => {
                    return Err(ConfigError::new(format!(
                        "unsupported permission policy: {other}; expected deny_all or approve_all"
                    )));
                }
            })
        }
    };
}

session_fields!(apply_session_fields, SessionConfig);
session_fields!(apply_resume_fields, ResumeSessionConfig);

fn parse_transport(o: &Options) -> Result<Transport> {
    let kind = o.string("type")?.unwrap_or_else(|| "stdio".to_string());
    let connection_token = o.first_string(&["connectionToken", "tcpConnectionToken"])?;
    let port = || -> Result<u16> {
        u16::try_from(o.u64("port")?.unwrap_or(0))
            .map_err(|_| ConfigError::new("port must be between 0 and 65535"))
    };

    match kind.as_str() {
        "stdio" => Ok(Transport::Stdio),
        "tcp" => Ok(Transport::Tcp {
            port: port()?,
            connection_token,
        }),
        "external" => Ok(Transport::External {
            host: o.string("host")?.unwrap_or_else(|| "127.0.0.1".to_string()),
            port: port()?,
            connection_token,
        }),
        other => Err(ConfigError::new(format!(
            "unsupported transport type: {other}"
        ))),
    }
}

fn parse_telemetry(o: &Options) -> Result<Option<TelemetryConfig>> {
    let mut config = TelemetryConfig::new();
    let mut configured = false;

    if let Some(endpoint) = o.string("otlpEndpoint")? {
        config = config.with_otlp_endpoint(endpoint);
        configured = true;
    }
    if let Some(file_path) = o.string("filePath")? {
        config = config.with_file_path(PathBuf::from(file_path));
        configured = true;
    }
    if let Some(source_name) = o.string("sourceName")? {
        config = config.with_source_name(source_name);
        configured = true;
    }
    if let Some(capture) = o.bool("captureContent")? {
        config = config.with_capture_content(capture);
        configured = true;
    }
    if let Some(exporter) = o.string("exporterType")? {
        let exporter = match exporter.as_str() {
            "otlp-http" | "otlpHttp" => OtelExporterType::OtlpHttp,
            "file" => OtelExporterType::File,
            other => {
                return Err(ConfigError::new(format!(
                    "unsupported telemetry exporter: {other}"
                )));
            }
        };
        config = config.with_exporter_type(exporter);
        configured = true;
    }

    Ok(configured.then_some(config))
}

fn parse_log_level(level: &str) -> Result<LogLevel> {
    match level {
        "none" => Ok(LogLevel::None),
        "error" => Ok(LogLevel::Error),
        "warning" | "warn" => Ok(LogLevel::Warning),
        "info" => Ok(LogLevel::Info),
        "debug" => Ok(LogLevel::Debug),
        "all" | "trace" => Ok(LogLevel::All),
        other => Err(ConfigError::new(format!("unsupported log level: {other}"))),
    }
}

/// A JSON object whose keys are looked up as camelCase first, then snake_case.
/// `null` counts as absent; any other value of the wrong type is an error.
struct Options {
    map: Map<String, Value>,
}

impl Options {
    fn parse(input: Input<'_>) -> Result<Self> {
        let value = match input {
            Input::None | Input::Value(Value::Null) => return Ok(Self { map: Map::new() }),
            Input::Json(raw) if raw.trim().is_empty() => return Ok(Self { map: Map::new() }),
            Input::Json(raw) => serde_json::from_str(raw)
                .map_err(|error| ConfigError::new(format!("invalid options JSON: {error}")))?,
            Input::Value(value) => value,
        };

        Self::from_value(value, "options")
    }

    fn from_value(value: Value, name: &str) -> Result<Self> {
        match value {
            Value::Object(map) => Ok(Self { map }),
            // PHP's json_encode([]) produces an empty JSON array.
            Value::Array(items) if items.is_empty() => Ok(Self { map: Map::new() }),
            _ => Err(ConfigError::new(format!("{name} must be a JSON object"))),
        }
    }

    fn get(&self, key: &str) -> Option<&Value> {
        self.map
            .get(key)
            .or_else(|| self.map.get(&to_snake_case(key)))
            .filter(|value| !value.is_null())
    }

    fn string(&self, key: &str) -> Result<Option<String>> {
        self.get(key)
            .map(|value| {
                value
                    .as_str()
                    .map(ToString::to_string)
                    .ok_or_else(|| wrong_type(key, "a string"))
            })
            .transpose()
    }

    /// A string restricted to `allowed`; the SDK's own enums would silently accept anything.
    fn one_of(&self, key: &str, allowed: &[&str]) -> Result<Option<String>> {
        match self.string(key)? {
            Some(value) if !allowed.contains(&value.as_str()) => Err(ConfigError::new(format!(
                "{key} must be one of: {}",
                allowed.join(", ")
            ))),
            value => Ok(value),
        }
    }

    fn first_string(&self, keys: &[&str]) -> Result<Option<String>> {
        for key in keys {
            if let Some(value) = self.string(key)? {
                return Ok(Some(value));
            }
        }
        Ok(None)
    }

    fn bool(&self, key: &str) -> Result<Option<bool>> {
        self.get(key)
            .map(|value| value.as_bool().ok_or_else(|| wrong_type(key, "a boolean")))
            .transpose()
    }

    fn u64(&self, key: &str) -> Result<Option<u64>> {
        self.get(key)
            .map(|value| {
                value
                    .as_u64()
                    .ok_or_else(|| wrong_type(key, "a non-negative integer"))
            })
            .transpose()
    }

    fn strings(&self, key: &str) -> Result<Option<Vec<String>>> {
        self.get(key)
            .map(|value| {
                value
                    .as_array()
                    .and_then(|items| {
                        items
                            .iter()
                            .map(|item| item.as_str().map(ToString::to_string))
                            .collect::<Option<Vec<_>>>()
                    })
                    .ok_or_else(|| wrong_type(key, "a list of strings"))
            })
            .transpose()
    }

    fn string_map(&self, key: &str) -> Result<Option<HashMap<String, String>>> {
        self.get(key)
            .map(|value| {
                as_object(value)
                    .and_then(|object| {
                        object
                            .iter()
                            .map(|(k, v)| v.as_str().map(|v| (k.clone(), v.to_string())))
                            .collect::<Option<HashMap<_, _>>>()
                    })
                    .ok_or_else(|| wrong_type(key, "an object of strings"))
            })
            .transpose()
    }

    fn object(&self, key: &str) -> Result<Option<Options>> {
        self.get(key)
            .map(|value| Self::from_value(value.clone(), key))
            .transpose()
    }

    fn deserialize<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>> {
        self.get(key)
            .map(|value| {
                serde_json::from_value(value.clone())
                    .or_else(|error| match value {
                        // An empty PHP array encodes as `[]` even where a map is expected.
                        Value::Array(items) if items.is_empty() => {
                            serde_json::from_value(Value::Object(Map::new())).map_err(|_| error)
                        }
                        _ => Err(error),
                    })
                    .map_err(|error| ConfigError::new(format!("{key}: {error}")))
            })
            .transpose()
    }
}

fn as_object(value: &Value) -> Option<std::borrow::Cow<'_, Map<String, Value>>> {
    match value {
        Value::Object(map) => Some(std::borrow::Cow::Borrowed(map)),
        Value::Array(items) if items.is_empty() => Some(std::borrow::Cow::Owned(Map::new())),
        _ => None,
    }
}

fn wrong_type(key: &str, expected: &str) -> ConfigError {
    ConfigError::new(format!("{key} must be {expected}"))
}

fn to_snake_case(key: &str) -> String {
    let mut snake = String::with_capacity(key.len() + 4);
    for ch in key.chars() {
        if ch.is_ascii_uppercase() {
            snake.push('_');
            snake.push(ch.to_ascii_lowercase());
        } else {
            snake.push(ch);
        }
    }
    snake
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_client_options() {
        let options = client_options(Some(
            r#"{"cwd":"/tmp","extraArgs":["--quiet"],"transport":{"type":"tcp","port":0},"logLevel":"debug"}"#,
        ))
        .unwrap();

        assert_eq!(options.working_directory, PathBuf::from("/tmp"));
        assert_eq!(options.extra_args, vec!["--quiet".to_string()]);
        assert!(matches!(options.transport, Transport::Tcp { port: 0, .. }));
        assert_eq!(options.log_level, Some(LogLevel::Debug));
    }

    #[test]
    fn parses_message_options() {
        let options = message_options(
            "hello".to_string(),
            Some(r#"{"mode":"immediate","timeoutMs":250}"#),
        )
        .unwrap();

        assert_eq!(options.prompt, "hello");
        assert_eq!(options.mode, Some(DeliveryMode::Immediate));
        assert_eq!(options.wait_timeout, Some(Duration::from_millis(250)));
    }

    #[test]
    fn rejects_unknown_permission_policy_for_create_and_resume() {
        let input = Some(r#"{"permissionPolicy":"later"}"#);

        assert!(session_config(input).is_err());
        assert!(resume_config("session-1".to_string(), input).is_err());
    }

    #[test]
    fn injects_resume_session_id() {
        let config = resume_config("session-1".to_string(), Input::None).unwrap();

        assert_eq!(config.session_id, SessionId::from("session-1"));
    }

    #[test]
    fn accepts_snake_case_keys_everywhere() {
        let options = message_options("hi".to_string(), Some(r#"{"timeout_seconds":3}"#)).unwrap();
        assert_eq!(options.wait_timeout, Some(Duration::from_secs(3)));

        let error = session_config(Some(r#"{"permission_policy":"later"}"#)).unwrap_err();
        assert!(error.to_string().contains("later"));

        let error = resume_config("s".to_string(), Some(r#"{"streaming":"yes"}"#)).unwrap_err();
        assert_eq!(error.to_string(), "streaming must be a boolean");
    }

    #[test]
    fn rejects_wrong_typed_known_keys() {
        let error = session_config(Some(r#"{"availableTools":["a",1]}"#)).unwrap_err();
        assert_eq!(
            error.to_string(),
            "availableTools must be a list of strings"
        );

        let error = client_options(Some(r#"{"transport":"tcp"}"#)).unwrap_err();
        assert_eq!(error.to_string(), "transport must be a JSON object");
    }

    #[test]
    fn parses_every_set_model_option() {
        use github_copilot_sdk::types::{AutoTier, AutoTierPreference, ContextTier, FusionTier};

        let options = set_model_options(serde_json::json!({
            "reasoningEffort": "high",
            "reasoning_summary": "concise",
            "contextTier": "long_context",
            "modelCapabilities": {"supports": {"vision": false}, "limits": {"max_prompt_tokens": 1000}},
            "autoTier": "intelligence",
        }))
        .unwrap()
        .unwrap();

        assert_eq!(options.reasoning_effort.as_deref(), Some("high"));
        assert_eq!(
            serde_json::to_value(&options.reasoning_summary).unwrap(),
            "concise"
        );
        assert_eq!(options.context_tier, Some(ContextTier::LongContext));
        let capabilities = options.model_capabilities.unwrap();
        assert_eq!(capabilities.supports.unwrap().vision, Some(false));
        assert_eq!(capabilities.limits.unwrap().max_prompt_tokens, Some(1000));
        assert_eq!(
            options.auto_tier,
            Some(AutoTierPreference::Tier(AutoTier::Intelligence))
        );

        let fusion = set_model_options(serde_json::json!({"fusionTier": "max"}))
            .unwrap()
            .unwrap();
        assert_eq!(
            fusion.auto_tier,
            Some(AutoTierPreference::Fusion(FusionTier::Max))
        );

        let reset = set_model_options(serde_json::json!({"resetAutoTier": true}))
            .unwrap()
            .unwrap();
        assert_eq!(reset.auto_tier, Some(AutoTierPreference::Reset));
        assert!(
            set_model_options(serde_json::json!({"resetAutoTier": false}))
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn rejects_invalid_set_model_options() {
        let error =
            set_model_options(serde_json::json!({"reasoningSummary": "short"})).unwrap_err();
        assert_eq!(
            error.to_string(),
            "reasoningSummary must be one of: none, concise, detailed"
        );

        let error = set_model_options(serde_json::json!({"contextTier": "huge"})).unwrap_err();
        assert_eq!(
            error.to_string(),
            "contextTier must be one of: default, long_context"
        );

        let error =
            set_model_options(serde_json::json!({"autoTier": "fast", "fusionTier": "high"}))
                .unwrap_err();
        assert_eq!(
            error.to_string(),
            "autoTier, fusionTier and resetAutoTier cannot be combined"
        );

        assert!(set_model_options(serde_json::json!({"autoTier": ""})).is_err());
        assert!(set_model_options(serde_json::json!({"modelCapabilities": "x"})).is_err());

        let error = set_model_options(serde_json::json!({
            "modelCapabilities": {"supports": {"adaptive_thinking": "requried"}}
        }))
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            "modelCapabilities.supports.adaptive_thinking must be one of: unsupported, optional, required, adaptive_only"
        );
    }

    #[test]
    fn accepts_empty_php_arrays_inside_model_capabilities() {
        let options = set_model_options(serde_json::json!({
            "modelCapabilities": {
                "supports": [],
                "limits": {"max_prompt_tokens": 1000, "vision": {"supported_media_types": []}}
            }
        }))
        .unwrap()
        .unwrap();
        let limits = options.model_capabilities.unwrap().limits.unwrap();
        assert_eq!(limits.max_prompt_tokens, Some(1000));
        assert_eq!(limits.vision.unwrap().supported_media_types, Some(vec![]));

        let options = set_model_options(serde_json::json!({
            "modelCapabilities": {"limits": {"vision": []}, "supports": {"adaptive_thinking": "adaptive_only"}}
        }))
        .unwrap()
        .unwrap();
        assert!(
            options
                .model_capabilities
                .unwrap()
                .limits
                .unwrap()
                .vision
                .is_some()
        );
    }

    #[test]
    fn treats_empty_php_array_and_null_as_no_options() {
        assert!(set_model_options(Some("[]")).unwrap().is_none());
        assert!(
            set_model_options(Some(r#"{"reasoningEffort":null}"#))
                .unwrap()
                .is_none()
        );
        assert!(session_config(Some("[1]")).is_err());

        let options = client_options(Some(r#"{"env":[],"extraArgs":[]}"#)).unwrap();
        assert!(options.extra_args.is_empty());
        assert!(session_config(Some(r#"{"mcpServers":[]}"#)).is_ok());
    }

    #[test]
    fn accepts_decoded_values_like_json() {
        let value = serde_json::json!({"mode": "immediate", "timeout_ms": 250});
        let options = message_options("hi".to_string(), value).unwrap();
        assert_eq!(options.wait_timeout, Some(Duration::from_millis(250)));

        assert!(set_model_options(Some(Value::Null)).unwrap().is_none());
        assert!(set_model_options(serde_json::json!([])).unwrap().is_none());
        let error = session_config(serde_json::json!({"streaming": 1})).unwrap_err();
        assert_eq!(error.to_string(), "streaming must be a boolean");
    }
}
