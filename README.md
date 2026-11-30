`tiktoken` counts text tokens, converts text to token IDs, and decodes IDs back to bytes. It runs offline for people preparing or inspecting text for supported language models.

# What It Does

- **Count text:** Print a token count from inline text, a file, or stdin.
- **Inspect token IDs:** Print IDs and decode them with the selected encoding.
- **Select an encoding:** Choose an encoding directly or use its model name.

# How It Works

- Pass text to `tiktoken`, or select `count`, `encode`, or `decode`. Only the first word selects a command; `tiktoken -- count` counts the word `count`.
- Use `--file` for an explicit file, or pipe input through stdin.
- Read plain results from stdout; failures appear once on stderr.

# How it Really Works

- Token data is bundled; counting, encoding, decoding, and model listing make no network requests.
- The default encoding is `cl100k_base`. `--model` takes precedence over `--encoding`; an unknown model returns an error. An empty `--model` or `--file` counts as unset.
- File and stdin input lose exactly one final newline. Inline input keeps its trailing newlines. Existing-file read failures and filesystem inspection failures remain errors; text that cannot be a path is inline input. Ill-formed UTF-8 bytes are tokenized as U+FFFD, one per byte.
- Token IDs match OpenAI's `tiktoken` library. Releases before 1.2.0 differed for text that combines characters added in Unicode 16 or later with neighboring letters, and for contractions written with `ſ` (U+017F).
- A run of about a million whitespace characters is an error.
- Special-token markers in text are encoded as ordinary text. Decoding writes original token bytes, including bytes that form incomplete UTF-8, followed by a newline.
- `AGENT=1` makes help and catalog output compact. Counts, token IDs, decoded bytes, and version output remain the same.
- Exit 0 indicates success; exit 1 indicates an argument, input, encoding, decoding, or output failure. Commands read input and write stdout without changing files.

# Installation

Download the archive for your platform from [GitHub Releases](https://github.com/alexgorbatchev/tiktoken-cli/releases) and put the `tiktoken` executable on `PATH`. Releases cover Linux, macOS, and Windows on amd64 and arm64. Contributor commands are in [AGENTS.md](AGENTS.md). The last Go revision is on the `go-legacy` branch.

# Quick Start

```sh
tiktoken 'Hello, world!'
tiktoken encode 'hello world!'
printf '15339 1917 0\n' | tiktoken decode
tiktoken count --model gpt-4o --file article.txt
AGENT=1 tiktoken models
```

Sample Output for `tiktoken 'Hello, world!'`:

```text
4
```

# Options & Flags

Root, `count`, `encode`, and `decode`:

| Flag | Short | Default | Description |
| :--- | :--- | :--- | :--- |
| `--model <name>` | `-m` | unset | Choose a model's encoding; takes precedence |
| `--encoding <name>` | `-e` | `cl100k_base` | Choose an encoding directly |
| `--file <path>` | `-f` | unset | Read a file |
| `--help` | `-h` | `false` | Print command help |

Root metadata:

| Flag | Short | Default | Description |
| :--- | :--- | :--- | :--- |
| `--version` | `-V` | `false` | Print the raw version |

Supported encoding names: `o200k_base`, `o200k_harmony`, `cl100k_base`, `p50k_base`, `p50k_edit`, `r50k_base`, and `gpt2`. `models` prints model examples. The operational reference is [skills/tiktoken/SKILL.md](skills/tiktoken/SKILL.md).

# License

[MIT License](LICENSE), copyright 2026 Alex Gorbatchev.
