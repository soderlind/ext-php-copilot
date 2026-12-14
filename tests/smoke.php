<?php

declare(strict_types=1);

if (!extension_loaded('ext_php_copilot')) {
    fwrite(STDERR, "ext_php_copilot is not loaded\n");
    exit(1);
}

if (!class_exists(Copilot\Client::class) || !class_exists(Copilot\Session::class)) {
    fwrite(STDERR, "Copilot classes are not registered\n");
    exit(1);
}

if (!function_exists('copilot_sdk_version')) {
    fwrite(STDERR, "copilot_sdk_version is not registered\n");
    exit(1);
}

echo copilot_sdk_version(), PHP_EOL;

if (getenv('COPILOT_SMOKE_CLIENT') === '1') {
    $expectError = static function (callable $call, string $message): void {
        try {
            $call();
        } catch (Throwable $error) {
            if ($error->getMessage() === $message) {
                return;
            }
            fwrite(STDERR, "expected '{$message}', got '{$error->getMessage()}'\n");
            exit(1);
        }
        fwrite(STDERR, "expected exception '{$message}'\n");
        exit(1);
    };

    $expectError(static fn () => new Copilot\Client(['logLevel' => 5]), 'logLevel must be a string');
    $expectError(static fn () => new Copilot\Client(new stdClass()), 'options must be an array or JSON string');
    $expectError(static fn () => new Copilot\Client(['env' => ['A' => new stdClass()]]), 'unsupported value at options.env.A');

    $client = new Copilot\Client(['logLevel' => 'error', 'extraArgs' => [], 'env' => []]);
    $pong = $client->call('ping', ['message' => 'hi', 'list' => [1, 2.5, true, null]]);
    if (($pong['message'] ?? null) !== 'pong: hi') {
        fwrite(STDERR, "native array round trip failed\n");
        exit(1);
    }
    if (json_decode($client->statusJson(), true) != $client->status()) {
        fwrite(STDERR, "status() and statusJson() disagree\n");
        exit(1);
    }
    $client->stop();
    echo 'native arrays ok', PHP_EOL;

    $client = new Copilot\Client();
    $client->stop();
    $client->stop();

    try {
        $client->ping();
        fwrite(STDERR, "stopped client still answered ping\n");
        exit(1);
    } catch (Throwable $error) {
        if ($error->getMessage() !== 'Copilot client is stopped') {
            fwrite(STDERR, 'unexpected error: ' . $error->getMessage() . PHP_EOL);
            exit(1);
        }
    }

    echo 'client lifecycle ok', PHP_EOL;
}
