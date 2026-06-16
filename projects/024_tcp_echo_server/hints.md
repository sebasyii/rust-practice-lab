# Hints

Use these progressively. Do not jump to a later hint until you have tried the earlier one.

## Hint 1

TcpListener::accept awaits the next connection.

## Hint 2

tokio::select! can wait for either accept or shutdown.

## Hint 3

TcpStream::into_split gives owned read and write halves for a spawned task.
