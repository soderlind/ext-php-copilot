<?php

declare(strict_types=1);

use Copilot\Client;

$client = new Client([
    'cwd' => getcwd(),
]);

try {
    foreach ($client->models() as $model) {
        echo $model['id'] ?? '', PHP_EOL;
    }
} finally {
    $client->stop();
}
