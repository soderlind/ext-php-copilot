<?php

declare(strict_types=1);

namespace ExtPhpCopilot;

/**
 * One Copilot session with its own history. Create it with Copilot::conversation().
 */
final class Conversation
{
    /**
     * @internal Use Copilot::conversation().
     */
    public function __construct(
        private readonly \Copilot\Session $session,
        private readonly int $timeoutSeconds,
    ) {
    }

    /**
     * Sends a prompt and waits for one response event.
     *
     * @param array<string, mixed> $messageOptions
     * @return array<string, mixed>|null
     */
    public function ask(string $prompt, array $messageOptions = []): ?array
    {
        $eventJson = $this->session->sendAndWaitJson(
            $prompt,
            Json::encode($messageOptions + ['timeoutSeconds' => $this->timeoutSeconds])
        );

        return Json::decodeNullableObject($eventJson);
    }

    public function id(): string
    {
        return $this->session->id();
    }

    public function session(): \Copilot\Session
    {
        return $this->session;
    }

    /**
     * Disconnects the session. Safe to call more than once.
     */
    public function close(): void
    {
        $this->session->disconnect();
    }
}
