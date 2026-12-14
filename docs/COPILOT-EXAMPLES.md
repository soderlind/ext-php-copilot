<!-- markdownlint-disable MD013 MD024 -->

# Examples Reference

## Summary

This page documents the bundled scripts and common usage recipes. Run examples with the debug extension loaded.

## Requirements

| Requirement | Description |
| --- | --- |
| Extension build | Run `cargo build` before executing examples. |
| Extension path | macOS uses `target/debug/libext_php_copilot.dylib`; Linux uses `target/debug/libext_php_copilot.so`; Windows uses `target/debug/ext_php_copilot.dll` (no `lib` prefix). |
| Authentication | Set `GITHUB_COPILOT_TOKEN` or use explicit CLI-user configuration for local development. |

## Bundled Scripts

| Script | Purpose |
| --- | --- |
| `examples/basic.php` | Direct native client/session flow. |
| `examples/models.php` | Model listing. |
| `examples/streaming.php` | Streaming event polling. |
| `examples/generic_app.php` | Recommended wrapper flow for generic PHP apps. |
| `examples/multi_model.php` | Several models side by side with `conversation()`, plus a mid-conversation `setModel()` switch. Uses the logged-in CLI user. |

## Running Examples

### Synopsis

```sh
cargo build
php -d extension=target/debug/libext_php_copilot.dylib examples/basic.php
php -d extension=target/debug/libext_php_copilot.dylib examples/models.php
php -d extension=target/debug/libext_php_copilot.dylib examples/streaming.php
php -d extension=target/debug/libext_php_copilot.dylib examples/generic_app.php
php -d extension=target/debug/libext_php_copilot.dylib examples/multi_model.php
```

### Notes

Replace the extension path with the Linux `.so` or Windows `.dll` path when running on another platform.

## Recipe: Generic Wrapper Flow

### Description

Use `ExtPhpCopilot\Copilot` when integrating Copilot into an application. This flow keeps auth, session lifecycle, and cleanup in one wrapper.

### Example

```php
<?php

declare(strict_types=1);

require __DIR__ . '/../vendor/autoload.php';

use ExtPhpCopilot\Copilot;

$copilot = Copilot::fromEnvironment(
    cwd: getcwd(),
    copilotHome: __DIR__ . '/../var/copilot'
);

try {
    $copilot->assertAuthenticated();
    $event = $copilot->ask('Explain this project in one paragraph.');
    var_dump($event);
} finally {
    $copilot->close();
}
```

## Recipe: Direct Native Flow

### Description

Use `Copilot\Client` and `Copilot\Session` directly when you need raw SDK options or streaming/session control.

### Example

```php
use Copilot\Client;

$client = new Client([
    'cwd' => getcwd(),
    'githubToken' => getenv('GITHUB_COPILOT_TOKEN'),
    'useLoggedInUser' => false,
    'copilotHome' => __DIR__ . '/../var/copilot',
]);

$session = $client->createSession([
    'model' => 'gpt-5',
    'streaming' => true,
    'permissionPolicy' => 'deny_all',
]);

$event = $session->sendAndWait('Explain this project in one paragraph.');

$session->disconnect();
$client->stop();
```

## Recipe: Model Listing

### Description

Call `Copilot\Client::models()` to inspect available model metadata.

### Example

```php
$client = new Copilot\Client([
    'githubToken' => getenv('GITHUB_COPILOT_TOKEN'),
    'useLoggedInUser' => false,
    'copilotHome' => __DIR__ . '/../var/copilot',
]);

$models = $client->models();
print_r($models);

$client->stop();
```

## Recipe: Streaming Events

### Description

Create a streaming session, send a prompt with immediate delivery, and poll for events.

### Example

```php
$session = $client->createSession([
    'streaming' => true,
    'permissionPolicy' => 'deny_all',
]);

$session->send('Write a short haiku about PHP extensions.', [
    'mode' => 'immediate',
]);

while (($event = $session->nextEvent(1000)) !== null) {
    echo $event['type'] ?? 'event', PHP_EOL;
}
```

## Recipe: Live Acceptance Test

### Description

The acceptance test loads `.env`, verifies authentication, sends one prompt, and stores local Copilot CLI state under `var/copilot-acceptance`.

### Environment

```dotenv
GITHUB_COPILOT_TOKEN=your_token_here
```

### Command

```sh
cargo build
php -d extension=target/debug/libext_php_copilot.dylib tests/acceptance.php
```

## See Also

- [COPILOT-WRAPPER.md](COPILOT-WRAPPER.md)
- [COPILOT-NATIVE.md](COPILOT-NATIVE.md)
- [COPILOT-OPTIONS.md](COPILOT-OPTIONS.md)
