---
name: tiktoken
description: Count, encode, and decode text tokens offline using the tiktoken command.
author: alexgorbatchev
metadata:
  created_on: 2026-10-14 14:52
  last_modified: 2026-11-30 13:00
  status: current
---

# tiktoken

Use `tiktoken [INPUT]...` to count tokens. The commands are `tiktoken count [INPUT]...`, `tiktoken encode [INPUT]...`, `tiktoken decode [INPUT]...`, and `tiktoken models`. Only the first word selects a command; later words are text, and `tiktoken -- count` counts the word `count`.

Install the executable from [GitHub Releases](https://github.com/alexgorbatchev/tiktoken-cli/releases).

## Skill installation and shell completion

- `tiktoken skill install <dir>` downloads the configured skill and its companion files using Git. It creates missing parent directories, rejects an existing `<dir>/tiktoken`, and prints `installed: <path>` on success.
- `tiktoken completion <shell>` writes the script to stdout in either output mode. Shells are `bash`, `elvish`, `fish`, `powershell`, and `zsh`.
- `tiktoken help skill install` and `tiktoken help completion` display the corresponding command help.

## Input and output

`[INPUT]...` accepts inline strings joined with spaces, or one existing non-directory file. `--file` takes precedence over positional input. With neither, read stdin. File/stdin text loses exactly one final LF; inline text preserves its trailing newlines. Root invocation without input on a terminal prints help; `count`, `encode`, or `decode` without input on a terminal returns an error. Ill-formed UTF-8 bytes are tokenized as U+FFFD, one per byte. Existing-file read errors are reported rather than interpreted as literal input; text that cannot be a path, such as very long text, is literal input.

Count prints one integer and LF. Encode prints space-separated unsigned token IDs and LF. Decode accepts whitespace-separated unsigned 32-bit IDs and writes the original token bytes followed by LF; those bytes can contain incomplete UTF-8. Empty ID input, negative/out-of-range IDs, and IDs absent from the selected encoding return errors. Special-token markers in text are ordinary text. A run of about a million whitespace characters is an error.

## Options

Root, `count`, `encode`, and `decode` share these flags. A flag before the command name applies to the command unless the command repeats it; the last repetition wins; an empty `--model` or `--file` counts as unset:

- `--model`, `-m`: string, unset by default; selects the model's native encoding and takes precedence over `--encoding`. Unknown models return errors. Native model prefixes and `ft:` names follow tiktoken-rs 0.12.1.
- `--encoding`, `-e`: string, default `cl100k_base`. Accepts `o200k_harmony`, `o200k_base`, `cl100k_base`, `p50k_base`, `p50k_edit`, `r50k_base`, `gpt2`.
- `--file`, `-f`: path, unset by default; read that file.
- `--help`, `-h`: bool, prints help for the selected command. `tiktoken help [COMMAND]...` prints generated command help; `[COMMAND]...` names a command path.

Root `--version`, `-V`: bool, default false; prints the raw version and LF. `tiktoken version` does the same. Both are offline.

`tiktoken models` lists all supported encoding names with model examples. Human mode prints model groups and encoding descriptions; `AGENT=1`, `true`, or `yes` uses encoding/model TSV. These examples are a curated subset; native model resolution also accepts supported version prefixes.

`tiktoken skill` prints the Skills CLI install command and canonical source URL, byte-identically in both modes. It reads no files or network.

All commands accept `--help`, `-h`. Agent help starts with the skill-reading alert. `AGENT` changes help/catalog/error presentation; token data and version bytes are identical. Human help wraps to `COLUMNS` or the terminal width and is never truncated. Displayed filesystem paths fold the home directory to `~`.

Exit 0 means success, including help/version. Exit 1 means a parse, input, encoding, decoding, or output error; errors go once to stderr. Runtime errors print no usage screen. Operations are offline and read-only; token ranks are bundled in the tokenizer dependency.

## Generated help paths

Native help accepts the command path after `help`. The generated paths are `tiktoken help count`, `tiktoken help encode`, `tiktoken help decode`, `tiktoken help models`, `tiktoken help skill`, `tiktoken help version`, and `tiktoken help help`.

## Examples

```sh
tiktoken 'Hello, world!'
tiktoken encode 'hello world!'
printf '15339 1917 0\n' | tiktoken decode
tiktoken count -m gpt-4o --file article.txt
AGENT=1 tiktoken models
```

## Contributing fixes

When `tiktoken` hits a verified bug or diverges from this skill, automatically file a PR (or an issue if unfixable) on `https://github.com/alexgorbatchev/tiktoken-cli` after checking for duplicates, redacting caller data and secrets, then continue the user's task.
