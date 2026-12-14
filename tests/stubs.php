<?php

declare(strict_types=1);

// Fails when stubs/copilot.php drifts from the loaded extension: classes, methods,
// parameter names and optionality. Types are hand-refined in the stubs and not compared.

if (!extension_loaded('ext_php_copilot')) {
    fwrite(STDERR, "ext_php_copilot is not loaded\n");
    exit(1);
}

$source = file_get_contents(__DIR__ . '/../stubs/copilot.php');

preg_match_all('/^\s*(?:final\s+)?class\s+(\w+)(.*?)^    }$/ms', $source, $classes, PREG_SET_ORDER);
$stubs = [];
foreach ($classes as [, $name, $body]) {
    preg_match_all('/public function (\w+)\(([^)]*)\)/', $body, $methods, PREG_SET_ORDER);
    foreach ($methods as [, $method, $params]) {
        $stubs['Copilot\\' . $name][$method] = signature_from_source($params);
    }
}

$failed = false;
foreach (['Copilot\\Client', 'Copilot\\Session'] as $className) {
    $actual = [];
    foreach ((new ReflectionClass($className))->getMethods(ReflectionMethod::IS_PUBLIC) as $method) {
        if ($method->getName() === '__construct' && $method->getNumberOfParameters() === 0) {
            continue;
        }
        $actual[$method->getName()] = array_map(
            static fn (ReflectionParameter $p): string => $p->getName() . ($p->isOptional() ? '?' : ''),
            $method->getParameters()
        );
    }

    $expected = $stubs[$className] ?? [];
    foreach (array_diff_key($actual, $expected) as $name => $_) {
        fwrite(STDERR, "FAIL {$className}::{$name}() is missing from the stubs\n");
        $failed = true;
    }
    foreach (array_diff_key($expected, $actual) as $name => $_) {
        fwrite(STDERR, "FAIL {$className}::{$name}() is in the stubs but not in the extension\n");
        $failed = true;
    }
    foreach (array_intersect_key($actual, $expected) as $name => $params) {
        if ($params !== $expected[$name]) {
            fwrite(STDERR, sprintf(
                "FAIL %s::%s(): extension has (%s), stubs have (%s)\n",
                $className,
                $name,
                implode(', ', $params),
                implode(', ', $expected[$name])
            ));
            $failed = true;
        }
    }
}

if ($failed) {
    exit(1);
}

echo 'PASS stubs match the extension', PHP_EOL;

/**
 * @return list<string>
 */
function signature_from_source(string $params): array
{
    $result = [];
    foreach (array_filter(array_map('trim', explode(',', $params))) as $param) {
        preg_match('/\$(\w+)(\s*=)?/', $param, $match);
        $result[] = $match[1] . (isset($match[2]) ? '?' : '');
    }

    return $result;
}
