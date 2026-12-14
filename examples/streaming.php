<?php

declare(strict_types=1);

use Copilot\Client;

$client = new Client([
    'cwd' => getcwd(),
]);

$session = $client->createSession([
    'streaming' => true,
    'permissionPolicy' => 'deny_all',
]);

try {
    $session->send('Write a short haiku about PHP extensions.');

    while (($event = $session->nextEvent(30000)) !== null) {
        if (($event['type'] ?? null) === 'assistant.message_delta') {
            echo $event['data']['delta'] ?? '';
        }
        if (($event['type'] ?? null) === 'session.idle') {
            break;
        }
    }

    echo PHP_EOL;
} finally {
    $session->disconnect();
    $client->stop();
}
