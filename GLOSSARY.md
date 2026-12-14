# Glossary

Domain terms used across the extension, the PHP wrapper, and the docs.

**Client options**: array (or deprecated JSON string) that controls how the Copilot CLI process starts: program path, cwd, env, auth, transport, telemetry. Passed to `new Copilot\Client()`.

**Session config**: array (or deprecated JSON string) that configures a new Copilot session (model, tools, MCP servers, agents, permission policy). Passed to `createSession()`.

**Resume config**: the same fields as a session config, applied when reattaching to an existing session ID. Passed to `resumeSession()`.

**Message options**: per-prompt array, or deprecated JSON string, with delivery mode, timeout, attachments, and trace headers. Passed to `send()` / `sendAndWait()`.

**Permission policy**: how tool-permission requests are answered for a session: `deny_all` (default) or `approve_all`.

**Config translation module**: the `copilot-config` crate (`crates/copilot-config`). Turns the options above (decoded JSON values) into `github-copilot-sdk` configuration. It owns key aliasing (camelCase/snake_case) and type validation, and has no dependency on PHP.

**Value conversion seam**: `src/zval.rs`. Converts PHP values to and from JSON values with `json_encode()` semantics: sequential-key arrays become lists, other arrays become objects, and objects, resources, `NAN`, and `INF` are rejected with their path. Every native method that takes or returns an array goes through it.

**Live handle**: the native SDK object (client or session) that a PHP `Copilot\Client` or `Copilot\Session` owns until `stop()` or `disconnect()` releases it. After release, every call throws the "stopped" or "disconnected" error; releasing twice is a no-op.

**Conversation**: one Copilot session with its own history, as seen from the PHP wrapper (`ExtPhpCopilot\Conversation`). Created with `Copilot::conversation()`. Its session config is fixed when it is created.

**Default conversation**: the conversation `Copilot::ask()` uses. It is created lazily, replaced by `createSession()`, and closed by `close()`.
