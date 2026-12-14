<!-- markdownlint-disable MD013 MD024 -->

# Options Reference

## Summary

Native and wrapper methods accept options as PHP arrays. Native methods still accept a JSON-encoded string, but that is deprecated and will be removed in 0.3.0.

Option names use camelCase. Every key also accepts its snake_case form (for example `timeoutSeconds` or `timeout_seconds`); the camelCase key wins when both are present.

Unknown keys are ignored. A known key with the wrong type (for example `'streaming' => 'yes'`) throws an exception that names the key. `null` values are treated as absent, and an empty array `[]` is accepted wherever an object or map is expected.

## Option Groups

| Group | Used by |
| --- | --- |
| Client options | `new Copilot\Client($options)`, `CopilotConfig::$clientOptions` |
| Transport options | `clientOptions['transport']` |
| Telemetry options | `clientOptions['telemetry']` |
| Session options | `createSession()`, `resumeSession()`, `CopilotConfig::$sessionConfig`, `Copilot::ask()` |
| Message options | `send()`, `sendAndWait()`, `Copilot::ask()` |
| Set-model options | `Copilot\Session::setModel()` |

## Client Options

### Description

Client options control Copilot CLI process startup, authentication, transport, and telemetry.

### Reference

| Option | Type | Alias | Description |
| --- | --- | --- | --- |
| `programPath` | `string` | `program_path` | Explicit Copilot CLI path. |
| `cwd` | `string` | none | Working directory for the CLI server. |
| `env` | `array<string,string>` | none | Extra child-process environment map. |
| `envRemove` | `string[]` | `env_remove` | Environment variable names to remove. |
| `prefixArgs` | `string[]` | `prefix_args` | Arguments inserted before CLI server flags. |
| `extraArgs` | `string[]` | `extra_args` | Extra CLI arguments after transport flags. |
| `githubToken` | `string` | `github_token` | Token passed through the SDK auth-token flow. |
| `useLoggedInUser` | `bool` | `use_logged_in_user` | Allows existing logged-in CLI credentials. |
| `logLevel` | `string` | `log_level` | `none`, `error`, `warning`, `warn`, `info`, `debug`, `all`, or `trace`. |
| `sessionIdleTimeoutSeconds` | `int` | `session_idle_timeout_seconds` | CLI server idle timeout in seconds. |
| `copilotHome` | `string` | `copilot_home` | Isolated Copilot state directory. |
| `remote` | `bool` | none | Enables remote session support. |
| `transport` | `array` | none | Transport config. See [Transport Options](#transport-options). |
| `telemetry` | `array` | none | Telemetry config. See [Telemetry Options](#telemetry-options). |

### Example

```php
$client = new Copilot\Client([
    'cwd' => getcwd(),
    'githubToken' => getenv('GITHUB_COPILOT_TOKEN'),
    'useLoggedInUser' => false,
    'copilotHome' => __DIR__ . '/../var/copilot',
    'logLevel' => 'info',
]);
```

## Transport Options

### Description

`transport.type` controls how the extension talks to the Copilot CLI server.

### Reference

| Type | Options | Example |
| --- | --- | --- |
| `stdio` | none | `['transport' => ['type' => 'stdio']]` |
| `tcp` | `port`, defaults to `0` | `['transport' => ['type' => 'tcp', 'port' => 4141]]` |
| `external` | `host`, `port`; host defaults to `127.0.0.1`, port defaults to `0` | `['transport' => ['type' => 'external', 'host' => '127.0.0.1', 'port' => 4141]]` |

`tcp` and `external` also accept `connectionToken` (alias `tcpConnectionToken`), the token the CLI server expects on the connection. An unknown `type` throws.

## Telemetry Options

### Description

Telemetry options configure SDK telemetry export. Avoid `captureContent` unless your application is allowed to persist prompt and response content.

### Reference

| Option | Type | Alias | Description |
| --- | --- | --- | --- |
| `otlpEndpoint` | `string` | `otlp_endpoint` | OTLP HTTP endpoint. |
| `filePath` | `string` | `file_path` | Telemetry output file. |
| `sourceName` | `string` | `source_name` | Telemetry source name. |
| `captureContent` | `bool` | `capture_content` | Include prompt/response content in telemetry. |
| `exporterType` | `string` | `exporter_type` | `otlp-http`, `otlpHttp`, or `file`. |

### Example

```php
$client = new Copilot\Client([
    'telemetry' => [
        'exporterType' => 'file',
        'filePath' => __DIR__ . '/../var/copilot-telemetry.jsonl',
        'sourceName' => 'my-php-app',
        'captureContent' => false,
    ],
]);
```

## Session Options

### Description

Session options configure a Copilot conversation session. The wrapper merges `CopilotConfig::$sessionConfig` with per-call session config.

### Reference

| Option | Type | Description |
| --- | --- | --- |
| `sessionId` | `string` | Resume target. Injected by `resumeSession()`. |
| `model` | `string` | Model name. |
| `clientName` | `string` | App/client display name. |
| `reasoningEffort` | `string` | Requested reasoning effort. |
| `contextTier` | `string` | Context window tier, for example `default` or `long_context`. |
| `streaming` | `bool` | Enables streaming events. |
| `systemMessage` | `array` | System message config: `mode`, `content`, and `sections`. |
| `availableTools` | `array` | Tool allow-list passed to the SDK. |
| `excludedTools` | `array` | Tool deny-list passed to the SDK. |
| `mcpServers` | `array` | MCP server configuration passed to the SDK. |
| `enableConfigDiscovery` | `bool` | Allows SDK config discovery. |
| `skillDirectories` | `string[]` | Skill directories. |
| `instructionDirectories` | `string[]` | Instruction directories. |
| `disabledSkills` | `string[]` | Skills to disable. |
| `customAgents` | `array` | Custom agent definitions. |
| `defaultAgent` | `array` | Default agent config, for example `['excludedTools' => [...]]`. |
| `agent` | `string` | Agent for the session. |
| `infiniteSessions` | `array` | Infinite session config: `enabled`, `backgroundCompactionThreshold`, `bufferExhaustionThreshold`. |
| `provider` | `array` | Custom model provider (SDK `ProviderConfig`): `baseUrl` (required), `type` (`openai`, `azure`, `anthropic`, `google`), `wireApi`, `apiKey`, `bearerToken`, `headers`, `modelId`, `maxPromptTokens`, `maxOutputTokens`. |
| `enableSessionTelemetry` | `bool` | Enables session telemetry. |
| `configDir` | `string` | Config directory. |
| `workingDirectory` | `string` | Session working directory. |
| `gitHubToken` | `string` | Session-level GitHub token. `githubToken` is also accepted. |
| `includeSubAgentStreamingEvents` | `bool` | Includes sub-agent streaming events. |
| `permissionPolicy` | `string` | Extension helper: `deny_all`, `denyAll`, `approve_all`, or `approveAll`. Defaults to `deny_all`. |

### Example

```php
$session = $client->createSession([
    'model' => 'gpt-5',
    'clientName' => 'my-php-app',
    'streaming' => true,
    'permissionPolicy' => 'deny_all',
]);
```

## Message Options

### Description

Message options configure prompt delivery and wait behavior.

### Reference

| Option | Type | Alias | Description |
| --- | --- | --- | --- |
| `mode` | `string` | none | Delivery mode, commonly `enqueue` or `immediate`. |
| `timeoutSeconds` | `int` | `timeout_seconds` | Wait timeout in seconds for `sendAndWait()` or `ask()`. |
| `timeoutMs` | `int` | `timeout_ms` | Wait timeout in milliseconds. |
| `attachments` | `array` | none | SDK attachment list. |
| `requestHeaders` | `array<string,string>` | `request_headers` | Request header map. |
| `traceparent` | `string` | none | W3C traceparent value. |
| `tracestate` | `string` | none | W3C tracestate value. |

### Example

```php
$event = $session->sendAndWait('Summarize this class.', [
    'mode' => 'immediate',
    'timeoutSeconds' => 90,
    'requestHeaders' => ['x-request-id' => bin2hex(random_bytes(8))],
]);
```

## Set-Model Options

### Description

Set-model options configure a session model change.

### Reference

| Option | Type | Alias | Description |
| --- | --- | --- | --- |
| `reasoningEffort` | `string` | `reasoning_effort` | Requested reasoning effort for the new model, for example `low`, `medium`, `high`, `xhigh`, or `max`. |
| `reasoningSummary` | `string` | `reasoning_summary` | `none`, `concise`, or `detailed`. `none` suppresses reasoning summaries. |
| `contextTier` | `string` | `context_tier` | `default` or `long_context`. |
| `modelCapabilities` | `array` | `model_capabilities` | Capability overrides: `supports` (`vision`, `toolCalls`, `reasoningEffort`, `adaptive_thinking`) and `limits` (`max_prompt_tokens`, `max_output_tokens`, `max_context_window_tokens`, `vision`). Only the keys you set are applied. |
| `autoTier` | `string` | `auto_tier` | Auto routing tier, for example `efficiency`, `balance`, `intelligence`, or `fast`. Only valid when the model is `auto`. |
| `fusionTier` | `string` | `fusion_tier` | Copilot Fusion tier: `standard`, `high`, or `max`. Valid when the model is `fusion` or `auto`. |
| `resetAutoTier` | `bool` | `reset_auto_tier` | `true` returns to the provider's default Auto routing. |

`autoTier`, `fusionTier`, and `resetAutoTier` are mutually exclusive. Leaving all three out keeps the current Auto routing preference. An unknown `reasoningSummary`, `contextTier`, or `fusionTier` value throws.

The `modelCapabilities` sub-keys are the SDK's own names: snake_case for the `limits` keys and `adaptive_thinking`, camelCase for the rest. `adaptive_thinking` must be `unsupported`, `optional`, `required`, or `adaptive_only`. An empty array is accepted for `supports`, `limits`, and `limits.vision`.

### Example

```php
$session->setModel('gpt-5', [
    'reasoningEffort' => 'high',
    'reasoningSummary' => 'concise',
    'contextTier' => 'long_context',
]);

$session->setModel('auto', ['autoTier' => 'intelligence']);
```

## See Also

- [COPILOT-WRAPPER.md](COPILOT-WRAPPER.md)
- [COPILOT-NATIVE.md](COPILOT-NATIVE.md)
- [COPILOT-EXAMPLES.md](COPILOT-EXAMPLES.md)
