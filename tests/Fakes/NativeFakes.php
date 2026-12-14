<?php

declare(strict_types=1);

// In-memory stand-ins for the native classes, loaded only when the extension is absent.

namespace Copilot;

final class Client
{
    /** @var list<Session> */
    public array $sessions = [];
    public bool $stopped = false;

    public function __construct(public readonly array|string|null $options = null)
    {
    }

    public function createSession(array|string|null $config = null): Session
    {
        $this->assertRunning();

        return $this->sessions[] = new Session('session-' . (count($this->sessions) + 1), $config ?? []);
    }

    public function authStatus(): array
    {
        $this->assertRunning();

        return ['isAuthenticated' => true];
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

    public function __construct(private readonly string $id, public readonly array|string $config)
    {
    }

    public function id(): string
    {
        $this->assertConnected();

        return $this->id;
    }

    public function sendAndWait(string $prompt, array|string|null $options = null): ?array
    {
        $this->assertConnected();

        return ['session' => $this->id, 'prompt' => $prompt, 'options' => $options];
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
