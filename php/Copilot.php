<?php

declare(strict_types=1);

namespace ExtPhpCopilot;

use ExtPhpCopilot\Exception\AuthenticationException;
use ExtPhpCopilot\Exception\ConfigurationException;

final class Copilot
{
    private \Copilot\Client $client;
    private ?Conversation $default = null;

    /** @var array<string, mixed>|null */
    private ?array $defaultSessionConfig = null;

    /** @var \WeakMap<Conversation, true> */
    private \WeakMap $conversations;

    public function __construct(private readonly CopilotConfig $config)
    {
        if (!class_exists(\Copilot\Client::class, false)) {
            throw new ConfigurationException('The ext_php_copilot PHP extension is not loaded.');
        }

        $this->conversations = new \WeakMap();
        $this->client = new \Copilot\Client(Json::encode($this->clientOptions()));
    }

    /**
     * @param array<string, mixed>|CopilotConfig $config
     */
    public static function fromConfig(array|CopilotConfig $config): self
    {
        return new self($config instanceof CopilotConfig ? $config : CopilotConfig::fromArray($config));
    }

    public static function fromEnvironment(?string $cwd = null, ?string $copilotHome = null): self
    {
        return new self(CopilotConfig::fromEnvironment($cwd, $copilotHome));
    }

    public static function forCliUser(?string $cwd = null, ?string $copilotHome = null): self
    {
        return new self(CopilotConfig::forCliUser($cwd, $copilotHome));
    }

    /**
     * @return array<string, mixed>
     */
    public function authStatus(): array
    {
        return Json::decodeObject($this->client->authStatusJson());
    }

    public function assertAuthenticated(): void
    {
        $status = $this->authStatus();

        if (($status['isAuthenticated'] ?? false) !== true) {
            $message = is_string($status['statusMessage'] ?? null)
                ? $status['statusMessage']
                : 'GitHub Copilot authentication failed.';

            throw new AuthenticationException($message);
        }
    }

    /**
     * Starts a new, independent conversation. Other conversations are not affected.
     *
     * @param array<string, mixed> $sessionConfig
     */
    public function conversation(array $sessionConfig = []): Conversation
    {
        return $this->open($this->sessionConfig($sessionConfig));
    }

    /**
     * Replaces the default conversation used by ask(), disconnecting the previous one.
     *
     * @param array<string, mixed> $sessionConfig
     */
    public function createSession(array $sessionConfig = []): \Copilot\Session
    {
        $config = $this->sessionConfig($sessionConfig);

        $this->default?->close();
        $this->default = null;
        $this->default = $this->open($config);
        $this->defaultSessionConfig = $config;

        return $this->default->session();
    }

    /**
     * Asks in the default conversation, creating it on first use.
     *
     * @param array<string, mixed> $messageOptions
     * @param array<string, mixed> $sessionConfig Applies only when the default conversation is created.
     * @return array<string, mixed>|null
     */
    public function ask(string $prompt, array $messageOptions = [], array $sessionConfig = []): ?array
    {
        if ($this->default === null) {
            $this->createSession($sessionConfig);
        } elseif ($sessionConfig !== [] && $this->sessionConfig($sessionConfig) !== $this->defaultSessionConfig) {
            throw new ConfigurationException(
                'The session config only applies when the conversation is created; '
                . 'use conversation() for a different config.'
            );
        }

        return $this->default->ask($prompt, $messageOptions);
    }

    public function client(): \Copilot\Client
    {
        return $this->client;
    }

    public function session(): ?\Copilot\Session
    {
        return $this->default?->session();
    }

    /**
     * Closes every conversation this instance created, then stops the client.
     */
    public function close(): void
    {
        foreach ($this->conversations as $conversation => $_) {
            $conversation->close();
        }

        $this->default = null;
        $this->defaultSessionConfig = null;
        $this->client->stop();
    }

    public function __destruct()
    {
        try {
            $this->close();
        } catch (\Throwable) {
        }
    }

    /**
     * @return array<string, mixed>
     */
    private function clientOptions(): array
    {
        $options = $this->config->clientOptions;
        $options['useLoggedInUser'] = $this->config->useLoggedInUser;
        $options['copilotHome'] = $this->config->copilotHome;

        if ($this->config->cwd !== null) {
            $options['cwd'] = $this->config->cwd;
        }

        if ($this->config->githubToken !== null) {
            $options['githubToken'] = $this->config->githubToken;
        }

        return $options;
    }

    /**
     * @param array<string, mixed> $config
     */
    private function open(array $config): Conversation
    {
        $session = $this->client->createSession(Json::encode($config));
        $conversation = new Conversation($session, $this->config->timeoutSeconds);
        $this->conversations[$conversation] = true;

        return $conversation;
    }

    /**
     * @param array<string, mixed> $overrides
     * @return array<string, mixed>
     */
    private function sessionConfig(array $overrides): array
    {
        $config = $overrides + $this->config->sessionConfig + [
            'permissionPolicy' => $this->config->permissionPolicy,
        ];

        if ($this->config->model !== null && !array_key_exists('model', $config)) {
            $config['model'] = $this->config->model;
        }

        return $config;
    }
}
