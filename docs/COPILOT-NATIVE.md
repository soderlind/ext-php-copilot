<!-- markdownlint-disable MD013 MD024 -->

# Native Extension API Reference

## Summary

The native API exposes the Rust extension directly to PHP. Options, configs, and results are plain PHP arrays, so the PHP surface can track the Copilot SDK without introducing many PHP value objects.

Use this API when you need raw status calls, model listing, manual session control, streaming event polling, or arbitrary SDK JSON-RPC calls.

## Namespace

```php
Copilot
```

## Symbols

| Symbol | Type | Description |
| --- | --- | --- |
| `copilot_sdk_version()` | function | Returns the extension crate version. |
| `Copilot\Client` | class | Starts and controls the Copilot CLI server connection. |
| `Copilot\Session` | class | Represents a Copilot conversation session. |

## Arrays and JSON

Option and config parameters accept an array, `null`, or (deprecated) a JSON string. Arrays are read the way `json_encode()` would see them:

- An array with sequential keys `0..n` is a list; any other array is an object. An empty array `[]` is accepted wherever an object or map is expected.
- Strings, integers, floats, booleans, and `null` map to their JSON equivalents.
- Objects, resources, `NAN`, and `INF` throw an exception that names the offending path, such as `unsupported value at config.mcpServers.local`.

Results come back as associative arrays, as if decoded with `json_decode($json, true)`.

Parameter names are the runtime names, so named arguments use snake_case: `resumeSession(session_id: $id)`, `nextEvent(timeout_ms: 250)`.

## Synopsis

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

## Global Function

### `copilot_sdk_version()`

```php
function copilot_sdk_version(): string
```

Returns the extension crate version as a semantic version string.

#### Example

```php
echo copilot_sdk_version(), PHP_EOL;
```

## `Copilot\Client`

### Description

Starts the Copilot CLI server and opens a client connection.

### `__construct()`

```php
public function __construct(array|string|null $options = null)
```

Creates a Copilot client from optional client options.

#### Parameters

| Name | Type | Description |
| --- | --- | --- |
| `$options` | `array\|string\|null` | Client options. See [COPILOT-OPTIONS.md](COPILOT-OPTIONS.md). A JSON string is deprecated. |

#### Throws

| Exception | Condition |
| --- | --- |
| `Throwable` | Options are invalid, or the Copilot CLI server cannot start. |

#### Example

```php
$client = new Copilot\Client([
    'githubToken' => getenv('GITHUB_COPILOT_TOKEN'),
    'useLoggedInUser' => false,
    'copilotHome' => __DIR__ . '/../var/copilot',
    'cwd' => getcwd(),
]);
```

### `ping()`

```php
public function ping(?string $message = null): string
```

Pings the Copilot server and returns the response as a JSON string.

#### Example

```php
$response = json_decode($client->ping('hello'), true, 512, JSON_THROW_ON_ERROR);
```

### `models()`

```php
public function models(): array
```

Returns a list of available model metadata.

#### Example

```php
foreach ($client->models() as $model) {
    echo $model['id'], PHP_EOL;
}
```

### `status()`

```php
public function status(): array
```

Returns general Copilot server status.

#### Example

```php
$status = $client->status();
```

### `authStatus()`

```php
public function authStatus(): array
```

Returns authentication status.

#### Example

```php
if (!($client->authStatus()['isAuthenticated'] ?? false)) {
    throw new RuntimeException('Copilot is not authenticated.');
}
```

### `call()`

```php
public function call(string $method, ?array $params = null): mixed
```

Calls an arbitrary Copilot SDK JSON-RPC method and returns its decoded result.

#### Parameters

| Name | Type | Description |
| --- | --- | --- |
| `$method` | `string` | SDK JSON-RPC method name. |
| `$params` | `?array` | Params object or list. |

#### Example

```php
$result = $client->call('ping', ['message' => 'hello']);
```

### `createSession()`

```php
public function createSession(array|string|null $config = null): Copilot\Session
```

Creates a new Copilot session.

#### Parameters

| Name | Type | Description |
| --- | --- | --- |
| `$config` | `array\|string\|null` | Session config. A JSON string is deprecated. |

#### Example

```php
$session = $client->createSession([
    'model' => 'gpt-5',
    'permissionPolicy' => 'deny_all',
]);
```

### `resumeSession()`

```php
public function resumeSession(string $session_id, array|string|null $config = null): Copilot\Session
```

Resumes an existing session id.

#### Parameters

| Name | Type | Description |
| --- | --- | --- |
| `$session_id` | `string` | Session id to resume. |
| `$config` | `array\|string\|null` | Resume config. A JSON string is deprecated. |

#### Example

```php
$session = $client->resumeSession($sessionId, [
    'permissionPolicy' => 'deny_all',
]);
```

### `stop()`

```php
public function stop(): void
```

Stops the Copilot client/server. Calling it more than once is safe.

## `Copilot\Session`

### Description

Represents an active or resumed Copilot conversation session.

### `id()`

```php
public function id(): string
```

Returns the session id.

### `workspacePath()`

```php
public function workspacePath(): ?string
```

Returns the session workspace path, or `null` when none is known.

### `remoteUrl()`

```php
public function remoteUrl(): ?string
```

Returns the remote URL, or `null` when none is known.

### `capabilities()`

```php
public function capabilities(): array
```

Returns session capabilities.

### `send()`

```php
public function send(string $prompt, array|string|null $options = null): string
```

Sends or enqueues a prompt and returns the message id.

#### Parameters

| Name | Type | Description |
| --- | --- | --- |
| `$prompt` | `string` | Prompt text. |
| `$options` | `array\|string\|null` | Message options. A JSON string is deprecated. |

#### Example

```php
$messageId = $session->send('List the top-level PHP files.', ['mode' => 'enqueue']);
```

### `sendAndWait()`

```php
public function sendAndWait(string $prompt, array|string|null $options = null): ?array
```

Sends a prompt and waits for the response event. Returns `null` if no response event arrives.

#### Parameters

| Name | Type | Description |
| --- | --- | --- |
| `$prompt` | `string` | Prompt text. |
| `$options` | `array\|string\|null` | Message options. A JSON string is deprecated. |

#### Example

```php
$event = $session->sendAndWait('Explain README.md.', ['timeoutSeconds' => 90]);
echo $event['data']['content'] ?? '', PHP_EOL;
```

### `messages()`

```php
public function messages(): array
```

Returns the list of session messages.

### `nextEvent()`

```php
public function nextEvent(?int $timeout_ms = null): ?array
```

Returns the next streaming event, or `null` when no event arrives before the timeout.

If the reader falls behind and the event buffer overflows, the dropped events are skipped and reading continues within the same timeout. Once the event stream is closed (the session or client has shut down), the method throws `Copilot session event stream is closed` instead of returning `null`, so a closed stream can't be mistaken for an idle one.

#### Example

```php
while (($event = $session->nextEvent(250)) !== null) {
    var_dump($event['type'] ?? null);
}
```

### `abort()`

```php
public function abort(): void
```

Aborts the active Copilot operation for the session.

### `setModel()`

```php
public function setModel(string $model, array|string|null $options = null): void
```

Changes the session model. The conversation history is kept. See [Set-Model Options](COPILOT-OPTIONS.md#set-model-options) for reasoning, context tier, capability, and Auto routing options.

#### Example

```php
$session->setModel('gpt-5', ['reasoningEffort' => 'medium']);
```

### `disconnect()`

```php
public function disconnect(): void
```

Disconnects the session. Calling it more than once is safe.

## Deprecated JSON methods

These methods return JSON strings and will be removed in 0.3.0. Passing a JSON string instead of an array to an options or config parameter is deprecated on the same schedule.

| Deprecated | Replacement |
| --- | --- |
| `Client::modelsJson(): string` | `Client::models(): array` |
| `Client::statusJson(): string` | `Client::status(): array` |
| `Client::authStatusJson(): string` | `Client::authStatus(): array` |
| `Client::callJson(string $method, ?string $params_json = null): string` | `Client::call(string $method, ?array $params = null): mixed` |
| `Session::capabilitiesJson(): string` | `Session::capabilities(): array` |
| `Session::sendAndWaitJson(string $prompt, array\|string\|null $options = null): string` | `Session::sendAndWait(...): ?array` |
| `Session::messagesJson(): string` | `Session::messages(): array` |
| `Session::nextEventJson(?int $timeout_ms = null): ?string` | `Session::nextEvent(?int $timeout_ms = null): ?array` |

## See Also

- [COPILOT-WRAPPER.md](COPILOT-WRAPPER.md)
- [COPILOT-OPTIONS.md](COPILOT-OPTIONS.md)
- [COPILOT-EXAMPLES.md](COPILOT-EXAMPLES.md)
