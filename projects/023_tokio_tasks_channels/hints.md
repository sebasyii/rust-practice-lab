# Hints

Use these progressively. Do not jump to a later hint until you have tried the earlier one.

## Hint 1

mpsc::channel returns a sender and receiver.

## Hint 2

Move numbers into the spawned producer task.

## Hint 3

recv().await returns None once every sender is dropped.
