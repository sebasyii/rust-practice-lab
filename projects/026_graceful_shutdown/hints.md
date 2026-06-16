# Hints

Use these progressively. Do not jump to a later hint until you have tried the earlier one.

## Hint 1

tokio::time::interval creates repeated ticks.

## Hint 2

The shutdown receiver must be mutable to await it inside select.

## Hint 3

Return from the loop when shutdown wins.
