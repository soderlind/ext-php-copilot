# Glossary

Domain terms used across the extension, the PHP wrapper, and the docs.

**Client options**: JSON object that controls how the Copilot CLI process starts: program path, cwd, env, auth, transport, telemetry. Passed to `new Copilot\Client()`.

**Session config**: JSON object that configures a new Copilot session (model, tools, MCP servers, agents, permission policy). Passed to `createSession()`.

**Resume config**: the same fields as a session config, applied when reattaching to an existing session ID. Passed to `resumeSession()`.

**Message options**: per-prompt JSON object (delivery mode, timeout, attachments, trace headers). Passed to `send()` / `sendAndWaitJson()`.

**Permission policy**: how tool-permission requests are answered for a session: `deny_all` (default) or `approve_all`.

**Config translation module**: the `copilot-config` crate (`crates/copilot-config`). Turns the JSON option strings above into `github-copilot-sdk` configuration. It owns key aliasing (camelCase/snake_case) and type validation, and has no dependency on PHP.

**Live handle**: the native SDK object (client or session) that a PHP `Copilot\Client` or `Copilot\Session` owns until `stop()` or `disconnect()` releases it. After release, every call throws the "stopped" or "disconnected" error; releasing twice is a no-op.

**Conversation**: one Copilot session with its own history, as seen from the PHP wrapper (`ExtPhpCopilot\Conversation`). Created with `Copilot::conversation()`. Its session config is fixed when it is created.

**Default conversation**: the conversation `Copilot::ask()` uses. It is created lazily, replaced by `createSession()`, and closed by `close()`.
