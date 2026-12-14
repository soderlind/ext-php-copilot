<!-- markdownlint-disable MD013 MD024 -->

# Changelog

All notable changes to this project will be documented in this file.

## [0.2.1] - 2026-12-14

### Added

- `Copilot\Session::setModel()` accepts every SDK model-switch option: `reasoningSummary`, `contextTier`, `modelCapabilities`, `autoTier`, `fusionTier`, and `resetAutoTier`, alongside `reasoningEffort`. Unknown enum values throw instead of being ignored.

## [0.2.0] - 2026-12-14

### Changed

- Updated `ext-php-rs` from `0.15.13` to `0.17.2` (adapted to `PhpException::from_message`).
- Updated `github-copilot-sdk` from `1.0.1` to `1.0.35` and refreshed locked Rust dependencies.
- Updated the default bundled GitHub Copilot CLI version from `1.0.62` to `1.0.112`.
- Updated GitHub Actions: `checkout@v7`, `upload-artifact@v7`, `download-artifact@v8`, `action-gh-release@v3`.
- Moved JSON option translation into the PHP-free `copilot-config` workspace crate, with one field table shared by create and resume. Its tests now run in CI (`cargo test -p copilot-config`).
- Every option key now accepts its snake_case form, not only client options.
- A known option key with the wrong type now throws an exception naming the key instead of being silently ignored. `null` values count as absent, and `[]` is accepted wherever an object or map is expected (for example `env`, `mcpServers`, `requestHeaders`).
- Native `Copilot\Client` and `Copilot\Session` share one live-handle module. The handle lock is no longer held during blocking SDK calls.
- `Session::nextEventJson()` now skips events dropped by a lagging reader, and it throws `Copilot session event stream is closed` when the stream has ended. Before, it returned `null` as if timed out.
- `Copilot::ask()` now throws `ConfigurationException` when `$sessionConfig` differs from the config the default conversation was created with. Before, it was silently ignored.
- `Copilot::close()` now disconnects every conversation it created before stopping the client.
- `stubs/copilot.php` now uses the runtime parameter names, so named arguments are snake_case (`session_id`, `timeout_ms`, `params_json`). The old camelCase names never worked at runtime.

### Added

- Native array methods: `Client::models()`, `status()`, `authStatus()`, `call()`, and `Session::capabilities()`, `sendAndWait()`, `messages()`, `nextEvent()`. They return PHP arrays instead of JSON strings.
- Option and config parameters (`new Client()`, `createSession()`, `resumeSession()`, `send()`, `sendAndWait()`, `setModel()`) now accept PHP arrays.
- `tests/stubs.php` checks `stubs/copilot.php` against the loaded extension with Reflection, and runs in CI.
- `ExtPhpCopilot\Conversation` and `Copilot::conversation()` for independent sessions side by side.
- Unit tests for the `Copilot` facade, using in-memory fakes of the native classes.

### Deprecated

- The `*Json` methods (`modelsJson()`, `statusJson()`, `authStatusJson()`, `callJson()`, `capabilitiesJson()`, `sendAndWaitJson()`, `messagesJson()`, `nextEventJson()`) and passing JSON strings as options or config. They will be removed in 0.3.0.

### Removed

- Internal `ExtPhpCopilot\Json` helper; the wrapper passes arrays to the native classes directly.
- Dead `add()` helper and its placeholder test from the extension crate.

## [0.1.6] - 2026-06-14

### Fixed

- Updated locked Rust dependencies to resolve Dependabot alerts for `tar` and `openssl`.

## [0.1.5] - 2026-06-14

### Changed

- Updated the default bundled GitHub Copilot CLI version from `1.0.48` to `1.0.62`.

## [0.1.4] - 2026-06-14

### Changed

- Updated `github-copilot-sdk` from `1.0.0-beta.4` to `1.0.1` and switched the SDK feature from `embedded-cli` to `bundled-cli`.

## [0.1.3] - 2026-05-16

### Changed

- Updated release builds to embed GitHub Copilot CLI `1.0.48` by default.

## [0.1.2] - 2026-05-16

### Added

- Added tag-driven release builds for Linux, macOS, and Windows with `no-cli` and `embedded-cli` archives.

### Fixed

- Made release packaging tolerate optional folders when publishing assets for older tags.

## [0.1.1] - 2026-05-16

### Fixed

- Replaced Rust test-binary linking in CI with `cargo check --all-targets --all-features` for PHP extension crates.
- Scoped the dynamic lookup linker flag to macOS so Linux builds use platform-appropriate linker flags.

## [0.1.0] - 2026-05-16

### Added

- Initial Rust PHP extension scaffold using `ext-php-rs`.
- GitHub Copilot SDK integration with embedded CLI support.
- Native PHP API with `Copilot\Client`, `Copilot\Session`, and `copilot_sdk_version()`.
- Generic Composer-friendly PHP wrapper with safer web-app defaults.
- Token, logged-in user, and isolated `copilotHome` authentication flows.
- macOS, Linux, and Windows build configuration.
- PHP stubs, examples, smoke test, unit tests, and live acceptance test.
- CI workflow for Rust formatting, build, test compilation, Clippy, PHP linting, unit tests, and Composer validation.
