<!-- markdownlint-disable MD013 -->

# ext-php-copilot

`ext-php-copilot` is a PHP 8.3+ extension, written in Rust with `ext-php-rs`, for driving GitHub Copilot through the Rust `github-copilot-sdk`. It ships a native API (`Copilot\Client`, `Copilot\Session`) and a PHP wrapper (`ExtPhpCopilot\Copilot`).

The extension uses the SDK's `bundled-cli` feature to bundle the GitHub Copilot CLI when built with `COPILOT_CLI_VERSION`, while still supporting `COPILOT_CLI_PATH` and PATH resolution for local development.

## Requirements

- PHP 8.3 or newer (NTS recommended), with development headers and `php-config` available.
- Nightly Rust, pinned in `rust-toolchain.toml`, because Windows extension builds require `abi_vectorcall`.
- GitHub Copilot CLI in `COPILOT_CLI_PATH` or PATH for dev builds, unless `COPILOT_CLI_VERSION` is set at build time.

## Install

Download a release archive for your OS from [GitHub Releases](https://github.com/soderlind/ext-php-copilot/releases). Pick `embedded-cli` unless you already manage the GitHub Copilot CLI yourself (see [Release Artifacts](#release-artifacts)). Each archive contains the extension library, the PHP wrapper (`php/`), stubs, docs, and examples.

Load the library in `php.ini`, or per run with `-d`:

```ini
extension=/path/to/libext_php_copilot.so
```

## Usage

With the PHP wrapper (`ExtPhpCopilot\` autoloads from `php/` through `composer.json`):

```php
use ExtPhpCopilot\Copilot;

$copilot = Copilot::fromEnvironment(cwd: getcwd(), copilotHome: __DIR__ . '/var/copilot');

try {
    $copilot->assertAuthenticated();
    $event = $copilot->ask('Explain this project in one paragraph.');
    echo $event['data']['content'] ?? '', PHP_EOL;
} finally {
    $copilot->close();
}
```

Or with the native classes, which take and return PHP arrays:

```php
$client = new Copilot\Client(['githubToken' => getenv('GITHUB_COPILOT_TOKEN'), 'useLoggedInUser' => false]);
$session = $client->createSession(['model' => 'gpt-5', 'permissionPolicy' => 'deny_all']);
$event = $session->sendAndWait('Say hello in one sentence.');
$session->disconnect();
$client->stop();
```

To use several models side by side, give each `conversation()` its own `model`, and switch a running conversation with `setModel()`. See [examples/multi_model.php](examples/multi_model.php).

See [docs/README.md](docs/README.md) for PHP wrapper usage, native extension methods, every supported option, and examples for each method.

> [!NOTE]
> Upgrading from 0.1.x: the `*Json` methods (`modelsJson()`, `sendAndWaitJson()`, `nextEventJson()`, …) and JSON-string options are deprecated and will be removed in 0.3.0. Use the array methods instead; see [COPILOT-NATIVE.md](docs/COPILOT-NATIVE.md#deprecated-json-methods).

## Build

```sh
cargo build
```

Build with a bundled Copilot CLI:

```sh
COPILOT_CLI_VERSION=1.0.112 cargo build --release
```

Run a PHP script with the debug extension on macOS:

```sh
php -d extension=target/debug/libext_php_copilot.dylib examples/basic.php
```

The library is `target/<profile>/libext_php_copilot.dylib` on macOS, `libext_php_copilot.so` on Linux, and `ext_php_copilot.dll` (no `lib` prefix) on Windows. Adjust the paths in the commands below for your OS.

## GitHub Copilot Token

The PHP wrapper accepts a GitHub token through `GITHUB_COPILOT_TOKEN`. Use an account with an active GitHub Copilot entitlement.

For local development, the simplest path is GitHub CLI:

```sh
gh auth login
printf 'GITHUB_COPILOT_TOKEN=%s\n' "$(gh auth token)" > .env
```

The `.env` file is ignored by Git and is loaded by `tests/acceptance.php`. For deployed apps, set `GITHUB_COPILOT_TOKEN` through the host secret manager or environment configuration instead of writing it to disk.

## Tests

| Command | Needs | Checks |
| --- | --- | --- |
| `cargo test -p copilot-config` | Rust | Option translation (the PHP-free `copilot-config` crate). |
| `php tests/unit.php` | PHP only | The PHP wrapper, against in-memory fakes of the native classes. |
| `php tests/lint.php` | PHP only | Syntax of every PHP file. |
| `php -d extension=… tests/stubs.php` | Built extension | `stubs/copilot.php` matches the loaded extension. |
| `php -d extension=… tests/smoke.php` | Built extension | Extension loads; set `COPILOT_SMOKE_CLIENT=1` to also start a client. |
| `php -d extension=… tests/acceptance.php` | Extension and token | Live round trip, see below. |

`cargo test` on the root crate can't link outside PHP, so CI runs `cargo check --all-targets` for it instead.

## Acceptance Test

Create a local `.env` file with a Copilot-enabled token:

```dotenv
GITHUB_COPILOT_TOKEN=your_token_here
```

Then run the live acceptance test:

```sh
cargo build
php -d extension=target/debug/libext_php_copilot.dylib tests/acceptance.php
```

The script loads `.env`, verifies authentication, sends one prompt, and stores local Copilot CLI state under `var/copilot-acceptance`.

## Platform Support

The Copilot SDK supports bundled CLI targets for macOS arm64/x64, Linux arm64/x64, and Windows arm64/x64. PHP extensions are ABI-specific, so release artifacts must be built per OS, architecture, PHP 8.3 patch version, ZTS/NTS mode, and debug/non-debug mode.

`cargo-php` is useful for install/stub workflows on macOS and Linux. Windows support should build through Cargo directly with PHP 8.3 development headers and `rust-lld`.

## Release Artifacts

Version tags build downloadable release archives for Linux, macOS, and Windows. Each OS gets two variants:

- `no-cli`: requires `COPILOT_CLI_PATH` or a GitHub Copilot CLI available on `PATH`.
- `embedded-cli`: uses the SDK `bundled-cli` feature to bundle the GitHub Copilot CLI selected by `COPILOT_CLI_VERSION` in the release workflow.

The release workflow currently defaults `COPILOT_CLI_VERSION` to GitHub Copilot CLI `1.0.112`.

Available releases are published on GitHub:

- [v0.2.1](https://github.com/soderlind/ext-php-copilot/releases/tag/v0.2.1) latest, makes `Copilot\Session::setModel()` accept every SDK model-switch option (reasoning summary, context tier, capability overrides, Auto and Fusion tiers).
- [v0.2.0](https://github.com/soderlind/ext-php-copilot/releases/tag/v0.2.0) adds native PHP array methods, `Conversation`, and `github-copilot-sdk` 1.0.35 with GitHub Copilot CLI `1.0.112`; deprecates the `*Json` methods.
- [v0.1.6](https://github.com/soderlind/ext-php-copilot/releases/tag/v0.1.6) resolves Dependabot alerts for locked Rust dependencies.
- [v0.1.5](https://github.com/soderlind/ext-php-copilot/releases/tag/v0.1.5) embeds GitHub Copilot CLI `1.0.62` by default in release builds.
- [v0.1.4](https://github.com/soderlind/ext-php-copilot/releases/tag/v0.1.4) updates to `github-copilot-sdk` 1.0.1 and the SDK `bundled-cli` feature.
- [v0.1.3](https://github.com/soderlind/ext-php-copilot/releases/tag/v0.1.3) embeds GitHub Copilot CLI `1.0.48` in the `embedded-cli` archives.
- [v0.1.2](https://github.com/soderlind/ext-php-copilot/releases/tag/v0.1.2) adds downloadable release archives for each OS and variant.
- [v0.1.1](https://github.com/soderlind/ext-php-copilot/releases/tag/v0.1.1) includes the initial CI portability fixes.

## License

MIT License.

Copyright (c) 2026 Per Søderlind.

## AI Contribution Attribution

When AI tools contribute to development, add an `Assisted-by` tag to the commit or pull request in this format:

```text
Assisted-by: AGENT_NAME:MODEL_VERSION [TOOL1] [TOOL2]
```

`AGENT_NAME` is the AI tool or framework, `MODEL_VERSION` the specific model version, and the optional tools are specialized analysis tools (for example clippy or cargo-php). Don't list basic development tools such as git, cargo, or editors.

This project is developed with GitHub Copilot.
