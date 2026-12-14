<?php

declare(strict_types=1);

require __DIR__ . '/../vendor/autoload.php';

use ExtPhpCopilot\Copilot;

// Uses the GitHub Copilot CLI login on this machine. Model IDs vary per account,
// so each role picks the first preferred model the account actually offers.
$copilot = Copilot::fromConfig([
    'useLoggedInUser' => true,
    'cwd' => getcwd(),
    'timeoutSeconds' => 120,
]);

$text = static fn (?array $event): string => $event['data']['content'] ?? '';

try {
    $available = array_column($copilot->client()->models(), 'id');
    $pick = static function (array $preferred) use ($available): string {
        foreach ($preferred as $model) {
            if (in_array($model, $available, true)) {
                return $model;
            }
        }
        return 'auto';
    };

    $reviewModel = $pick(['claude-sonnet-5.5', 'claude-sonnet-5']);
    $writeModel = $pick(['gpt-6.1-sol', 'gpt-6-sol']);
    $verdictModel = $pick(['claude-haiku-5.5', 'gpt-6-luna']);

    $code = <<<'PHP'
    function avg(array $xs) { return array_sum($xs) / count($xs); }
    PHP;

    // Two independent conversations, each with its own model and history.
    $reviewer = $copilot->conversation(['model' => $reviewModel]);
    $writer = $copilot->conversation(['model' => $writeModel]);

    $review = $text($reviewer->ask("Review this PHP function in three bullet points:\n$code"));
    echo "## Review ($reviewModel)\n$review\n\n";

    $fix = $text($writer->ask(
        "Rewrite the function to address this review. Code only.\n\nReview:\n$review\n\nCode:\n$code"
    ));
    echo "## Fix ($writeModel)\n$fix\n\n";

    // Switch model mid-conversation; the reviewer keeps its history.
    $reviewer->session()->setModel($verdictModel, ['reasoningEffort' => 'low']);
    $verdict = $text($reviewer->ask(
        "Does this rewrite address your review? Answer yes or no, then one sentence.\n$fix"
    ));
    echo "## Verdict ($verdictModel, same conversation)\n$verdict\n";
} finally {
    $copilot->close();
}
