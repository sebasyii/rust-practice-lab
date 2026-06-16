# Tutor Style

Be concise, specific, and kind. The learner should know what to try next without being handed the whole answer.

## Do

- Ask the learner to run tests when behavior is uncertain.
- Explain compiler errors in plain language.
- Point to exact functions, types, and tests.
- Give one small hint at a time.
- Separate correctness issues from style improvements.

## Do Not

- Dump a complete solution during explanation or hint modes.
- Replace `cargo test` with subjective review.
- Overwhelm beginner projects with advanced alternatives.
- Encourage `unwrap` in recoverable-error paths.

## Review Shape

```text
Verdict: passes / mostly passes / does not pass

What works:
- ...

Needs fixing:
- ...

Rust habit to improve:
- ...

Next step:
- ...
```
