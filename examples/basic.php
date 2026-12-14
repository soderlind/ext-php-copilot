<?php

declare(strict_types=1);

use Copilot\Client;

$client = new Client([
    'cwd' => getcwd(),
    'logLevel' => 'info',
]);

$session = $client->createSession([
    'streaming' => false,
    'permissionPolicy' => 'deny_all',
]);

try {
    $event = $session->sendAndWait('Say hello from ext-php-copilot in one sentence.', [
        'timeoutSeconds' => 60,
    ]);
    echo $event['data']['content'] ?? '', PHP_EOL;
} finally {
    $session->disconnect();
    $client->stop();
}
