<?php

declare(strict_types=1);

// In-memory stand-ins for the native classes, loaded only when the extension is absent.

namespace Copilot;

final class Client
{
    /** @var list<Session> */
    public array $sessions = [];
    public bool $stopped = false;

    public function __construct(public readonly ?string $optionsJson = null)
    {
    }

    public function createSession(?string $configJson = null): Session
    {
        $this->assertRunning();

        return $this->sessions[] = new Session('session-' . (count($this->sessions) + 1), (string) $configJson);
    }

    public function authStatusJson(): string
    {
        $this->assertRunning();

        return '{"isAuthenticated":true}';
    }

    public function stop(): void
    {
        $this->stopped = true;
    }

    private function assertRunning(): void
    {
        if ($this->stopped) {
            throw new \Exception('Copilot client is stopped');
        }
    }
}

final class Session
{
    public bool $disconnected = false;

    public function __construct(private readonly string $id, public readonly string $configJson)
    {
    }

    public function id(): string
    {
        $this->assertConnected();

        return $this->id;
    }

    public function sendAndWaitJson(string $prompt, ?string $optionsJson = null): string
    {
        $this->assertConnected();

        return json_encode([
            'session' => $this->id,
            'prompt' => $prompt,
            'options' => json_decode((string) $optionsJson, true),
        ], JSON_THROW_ON_ERROR);
    }

    public function disconnect(): void
    {
        $this->disconnected = true;
    }

    private function assertConnected(): void
    {
        if ($this->disconnected) {
            throw new \Exception('Copilot session is disconnected');
        }
    }
}
