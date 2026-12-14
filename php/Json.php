<?php

declare(strict_types=1);

namespace ExtPhpCopilot;

/**
 * JSON transport between the wrapper and the native extension.
 *
 * @internal
 */
final class Json
{
    /**
     * @param array<string, mixed> $value
     */
    public static function encode(array $value): string
    {
        return json_encode($value, JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES);
    }

    /**
     * @return array<string, mixed>
     */
    public static function decodeObject(string $json): array
    {
        $value = json_decode($json, true, 512, JSON_THROW_ON_ERROR);

        if (!is_array($value)) {
            throw new \UnexpectedValueException('Expected JSON object or array from ext-php-copilot.');
        }

        return $value;
    }

    /**
     * @return array<string, mixed>|null
     */
    public static function decodeNullableObject(string $json): ?array
    {
        $value = json_decode($json, true, 512, JSON_THROW_ON_ERROR);

        if ($value === null) {
            return null;
        }

        if (!is_array($value)) {
            throw new \UnexpectedValueException('Expected JSON object, array, or null from ext-php-copilot.');
        }

        return $value;
    }
}
