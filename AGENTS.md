---
created_on: 2026-10-14 14:54
last_modified: 2026-11-30 13:00
status: current
---

# tiktoken

Independent Rust CLI for offline token counting, encoding, and byte-preserving decoding. The last Go revision is on the `go-legacy` branch.

## Commands

- Prepare development dependencies: `just setup`.
- Build: `just build` writes `bin/tiktoken`.
- Run: `just run encode 'hello world!'`; agent mode: `just run-ai models`.
- Test: `just test`.
- Lint: `just lint`; complete gate: `just check`.
- Coverage: `just coverage`, at least 90% lines.
- CI (`.github/workflows/ci.yml`) runs `just check`; pushing a `v*` tag packages and publishes release archives (`.github/workflows/release.yml`).

## Contracts

- Use tiktoken-rs native model resolution, `encode` without allowed special tokens, and `decode_bytes`. Do not use `encode_ordinary`, which panics at the regex backtracking limit. Preserve incomplete UTF-8 token bytes on stdout.
- Keep `cl100k_base` as the default; `--model` takes precedence and an unknown model returns an error.
- Explicit file input precedes existing positional files, inline input, and stdin. Remove exactly one final LF from file/stdin input; preserve inline newlines. Existing-file failures must remain errors; text that cannot be a path is inline input.
- Root terminal invocation without input prints help. `count`, `encode`, and `decode` without input on a terminal return an error. Detect terminal state through `IsTerminal`.
- Keep the Go command names at the root. Only the first word selects a command; every later word is text. `parse` implements this with a subcommand-free parse of the same arguments.
- Replace each ill-formed UTF-8 byte with U+FFFD before tokenizing.
- Keep `tests/parity.rs` token vectors equal to the Go implementation. Where tiktoken-rs and Go disagree, OpenAI's Python `tiktoken` decides.
- `entry` is the error-reporting boundary; print each failure once, preserving output-write failures. Use cli-command-kit for native clap help and home folding.
- Update `skills/tiktoken/SKILL.md` and its `last_modified` in the same change as any command, argument, flag, default, environment, output, or side-effect change. Test the live command metadata with `skill_omissions`.

## Boundaries

- For executable behavior changes, add or update meaningful behavioral tests and apply the coverage scope and metrics in the `programming` skill. Prove regressions with a disabled implementation and restore it.
- Keep temporary evidence under `.tmp/`; tests use the system temporary directory. Persist standing rules here and progress outside this file.
