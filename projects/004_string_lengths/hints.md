# Hints

Use these progressively. Do not jump to a later hint until you have tried the earlier one.

## Hint 1

A slice of &str lets you borrow many strings without taking ownership.

## Hint 2

Iterator max_by_key can find the longest borrowed string.

## Hint 3

Use copied() when an iterator yields &&str and you need &str.
