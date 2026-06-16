# Hints

Use these progressively. Do not jump to a later hint until you have tried the earlier one.

## Hint 1

Use input.trim() before checking whether the string is empty.

## Hint 2

Parse into u32 first so values above u16::MAX can be reported as OutOfRange.

## Hint 3

Map parse failures into your own error enum.
