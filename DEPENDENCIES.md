---
created_on: 2026-10-14 14:56
last_modified: 2026-11-30 13:00
status: current
---

# Dependency mapping

| Go dependency | Rust dependency | Integration |
| :--- | :--- | :--- |
| `pkoukk/tiktoken-go` 0.1.7 | `tiktoken-rs` 0.12.1, MIT | Native model lookup, cached BPE tokenizers, ordinary-text encoding, byte decoding; bundled encoding assets. |
| `spf13/cobra` 1.8 | `clap` through `cli-command-kit`, MIT/Apache-2.0 | Native argument parsing and metadata, shared human/agent help. |
| Go standard error wrapping | `anyhow` 1.0.102, MIT/Apache-2.0 | Preserved I/O and tokenizer error chains; one reporting boundary. |
| Go temporary test files | `tempfile` 3.27.0, MIT/Apache-2.0 | Owned native test fixtures. |

`Cargo.lock` records exact resolved versions and registry checksums. API behavior was checked against the pinned crate sources and [clap's native Command documentation](https://docs.rs/clap/4.6.7/clap/struct.Command.html). The model lookup follows the pinned tiktoken-rs mapping rather than a hand-written model resolver; the catalog gives examples rather than claiming to enumerate every accepted model suffix.

## Observable migration decisions

- Commands and flags keep the Go names: `count`, `encode`, `decode`, `models`, `version`, and default counting. Raw version output is shared by `--version` and `version`; Go printed a name, commit, and build date.
- `models` keeps the Go layout, lists only names the resolver accepts, and adds the encodings and models that tiktoken-go does not know. `AGENT=1` prints TSV.
- Token vocabularies are bundled and match OpenAI's published SHA-256 sums. Go downloaded them on first use and honored `TIKTOKEN_CACHE_DIR`.
- Go's regexp2 tables stop at Unicode 15 and its case folding omits `ſ`, so its IDs differ from OpenAI's Python `tiktoken` 0.14.0 for characters added in Unicode 16 or later next to other letters or symbols, and for contractions such as `'ſ`. tiktoken-rs agrees with Python in those cases.
- Native `IsTerminal` replaces the character-device approximation, so `/dev/null` is empty input rather than a terminal.
- Failed reads of an existing positional file and metadata failures such as a symlink loop are reported, rather than silently counting its filename.
- Unknown and negative token IDs return a recoverable error; Go dropped them. Native `decode_bytes` preserves partial UTF-8 token sequences.
- Ill-formed UTF-8 input bytes become U+FFFD, as in Go; decoded token output remains raw bytes.
- Errors are printed once, without a usage screen.
