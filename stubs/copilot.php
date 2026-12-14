<?php

declare(strict_types=1);

// Hand-maintained: tests/stubs.php checks these signatures against the loaded extension.
// Parameter names are the runtime names, so named arguments use snake_case.

namespace Copilot {
    final class Client
    {
        /**
         * @param array<string, mixed>|string|null $options Client options; a JSON string is deprecated.
         */
        public function __construct(array|string|null $options = null) {}

        public function ping(?string $message = null): string
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        /** @return list<array<string, mixed>> */
        public function models(): array
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        /** @return array<string, mixed> */
        public function status(): array
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        /** @return array<string, mixed> */
        public function authStatus(): array
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        /**
         * @param array<string, mixed>|null $params
         */
        public function call(string $method, ?array $params = null): mixed
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        /**
         * @param array<string, mixed>|string|null $config Session config; a JSON string is deprecated.
         */
        public function createSession(array|string|null $config = null): Session
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        /**
         * @param array<string, mixed>|string|null $config Resume config; a JSON string is deprecated.
         */
        public function resumeSession(string $session_id, array|string|null $config = null): Session
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        public function stop(): void {}

        /** @deprecated Use models(). Removed in 0.3.0. */
        public function modelsJson(): string
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        /** @deprecated Use status(). Removed in 0.3.0. */
        public function statusJson(): string
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        /** @deprecated Use authStatus(). Removed in 0.3.0. */
        public function authStatusJson(): string
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        /** @deprecated Use call(). Removed in 0.3.0. */
        public function callJson(string $method, ?string $params_json = null): string
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }
    }

    final class Session
    {
        public function id(): string
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        public function workspacePath(): ?string
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        public function remoteUrl(): ?string
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        /** @return array<string, mixed> */
        public function capabilities(): array
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        /**
         * @param array<string, mixed>|string|null $options Message options; a JSON string is deprecated.
         * @return string The message ID.
         */
        public function send(string $prompt, array|string|null $options = null): string
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        /**
         * @param array<string, mixed>|string|null $options Message options; a JSON string is deprecated.
         * @return array<string, mixed>|null The response event, or null on timeout.
         */
        public function sendAndWait(string $prompt, array|string|null $options = null): ?array
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        /** @return list<array<string, mixed>> */
        public function messages(): array
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        /**
         * Returns the next event, or null when none arrives within the timeout.
         * Throws once the event stream is closed.
         *
         * @return array<string, mixed>|null
         */
        public function nextEvent(?int $timeout_ms = null): ?array
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        public function abort(): void {}

        /**
         * @param array<string, mixed>|string|null $options A JSON string is deprecated.
         */
        public function setModel(string $model, array|string|null $options = null): void {}

        public function disconnect(): void {}

        /** @deprecated Use capabilities(). Removed in 0.3.0. */
        public function capabilitiesJson(): string
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        /** @deprecated Use sendAndWait(). Removed in 0.3.0. */
        public function sendAndWaitJson(string $prompt, array|string|null $options = null): string
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        /** @deprecated Use messages(). Removed in 0.3.0. */
        public function messagesJson(): string
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }

        /** @deprecated Use nextEvent(). Removed in 0.3.0. */
        public function nextEventJson(?int $timeout_ms = null): ?string
        {
            throw new \LogicException('This is an ext-php-copilot stub.');
        }
    }
}

namespace {
    function copilot_sdk_version(): string
    {
        throw new \LogicException('This is an ext-php-copilot stub.');
    }
}
