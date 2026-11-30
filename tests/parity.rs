//! Behavior of the final Go release that this implementation preserves.

use cli_command_kit::Mode;
use std::ffi::OsString;
use tiktoken_cli::entry;

fn run_as(args: &[&str], input: &[u8], terminal: bool, mode: Mode) -> (u8, Vec<u8>, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let args = std::iter::once(&"tiktoken").chain(args).map(OsString::from);
    let code = entry(args, &mut &input[..], terminal, &mut out, &mut err, mode);
    (code, out, String::from_utf8(err).unwrap())
}

fn run(args: &[&str], input: &[u8]) -> String {
    let (code, out, err) = run_as(args, input, false, Mode::Human);
    assert_eq!((code, err.as_str()), (0, ""), "{args:?}");
    String::from_utf8(out).unwrap()
}

/// Encoding, text, and the token IDs the Go implementation prints for it.
const GO_TOKENS: &[(&str, &str, &str)] = &[
    (
        "cl100k_base",
        "fn main() { println!(\"{}\", 0xFF); }\r\n\treturn;",
        "8998 1925 368 314 14069 80978 220 15 9448 1237 1720 862 26",
    ),
    (
        "cl100k_base",
        "I'LL don't x'd  WE'VE 'S",
        "40 6 4178 1541 956 865 4265 220 20255 6 4592 364 50",
    ),
    (
        "cl100k_base",
        "\u{4e16}\u{754c}\u{3053}\u{3093}\u{306b}\u{3061}\u{306f} \u{c548}\u{b155} \u{645}\u{631}\u{62d}\u{628}\u{627}",
        "3574 244 98220 90115 96270 75265 243 24252 11318 30925 22071 5821",
    ),
    (
        "cl100k_base",
        "\u{1f642}\u{1f469}\u{200d}\u{1f469}\u{200d}\u{1f467} e\u{301} \u{a0}\u{2003}\u{3000}x",
        "9468 19044 9468 239 102 378 235 9468 239 102 378 235 9468 239 100 384 54939 17529 378 225 23249 87",
    ),
    (
        "cl100k_base",
        "<|endoftext|><|fim_prefix|> <|endofprompt|>",
        "27 91 8862 728 428 91 1822 91 69 318 14301 91 29 83739 408 1073 41681 91 29",
    ),
    (
        "cl100k_base",
        "12345678 \u{bd}\u{663}\u{664}\u{2167} 1.5e-3",
        "4513 10961 2495 220 27154 149 96 149 97 71567 100 220 16 13 20 68 12 18",
    ),
    (
        "cl100k_base",
        " \n\n  \t x   \n ",
        "4815 19827 865 5996 220",
    ),
    (
        "cl100k_base",
        "a\u{fffd}\u{fffd}b \u{200b}\u{feff}\u{7f}",
        "64 10178 65 30848 3305 221",
    ),
    (
        "o200k_base",
        "fn main() { println!(\"{}\", 0xFF); }\r\n\treturn;",
        "13682 2758 416 354 30266 184999 220 15 87 3254 2245 3014 1393 26",
    ),
    (
        "o200k_base",
        "I'LL don't x'd  WE'VE 'S",
        "40 6 7454 4128 1215 11062 220 26919 6 19511 461 50",
    ),
    (
        "o200k_base",
        "\u{4e16}\u{754c}\u{3053}\u{3093}\u{306b}\u{3061}\u{306f} \u{c548}\u{b155} \u{645}\u{631}\u{62d}\u{628}\u{627}",
        "28428 95839 24497 98931 60397 26537",
    ),
    (
        "o200k_base",
        "\u{1f642}\u{1f469}\u{200d}\u{1f469}\u{200d}\u{1f467} e\u{301} \u{a0}\u{2003}\u{3000}x",
        "37459 28823 102 2524 28823 102 2524 28823 100 319 13430 35753 33203 1397 87",
    ),
    (
        "o200k_base",
        "<|endoftext|><|fim_prefix|> <|endofprompt|>",
        "27 91 419 1440 919 91 3784 91 103473 33197 91 29 464 91 419 1440 82467 91 29",
    ),
    (
        "o200k_base",
        "12345678 \u{bd}\u{663}\u{664}\u{2167} 1.5e-3",
        "7633 19354 4388 220 27124 81473 98713 25371 100 220 16 13 20 68 12 18",
    ),
    (
        "o200k_base",
        " \n\n  \t x   \n ",
        "1202 45469 1215 10190 220",
    ),
    (
        "o200k_base",
        "a\u{fffd}\u{fffd}b \u{200b}\u{feff}\u{7f}",
        "64 10123 65 13131 5574 221",
    ),
    (
        "p50k_base",
        "fn main() { println!(\"{}\", 0xFF); }\r\n\treturn;",
        "22184 1388 3419 1391 44872 0 7203 90 92 1600 657 87 5777 1776 1782 201 198 197 7783 26",
    ),
    (
        "p50k_base",
        "I'LL don't x'd  WE'VE 'S",
        "40 6 3069 836 470 2124 1549 220 12887 6 6089 705 50",
    ),
    (
        "p50k_base",
        "\u{4e16}\u{754c}\u{3053}\u{3093}\u{306b}\u{3061}\u{306f} \u{c548}\u{b155} \u{645}\u{631}\u{62d}\u{628}\u{627}",
        "10310 244 45911 234 46036 22174 28618 2515 94 31676 23821 243 230 167 227 243 47048 26897 148 255 39848 12919",
    ),
    (
        "p50k_base",
        "\u{1f642}\u{1f469}\u{200d}\u{1f469}\u{200d}\u{1f467} e\u{301} \u{a0}\u{2003}\u{3000}x",
        "8582 25081 41840 102 447 235 41840 102 447 235 41840 100 304 136 223 5624 447 225 5099 222 87",
    ),
    (
        "p50k_base",
        "<|endoftext|><|fim_prefix|> <|endofprompt|>",
        "27 91 437 1659 5239 91 6927 91 69 320 62 40290 91 29 1279 91 437 1659 16963 457 91 29",
    ),
    (
        "p50k_base",
        "12345678 \u{bd}\u{663}\u{664}\u{2167} 1.5e-3",
        "10163 2231 30924 25208 149 96 149 97 158 227 100 352 13 20 68 12 18",
    ),
    (
        "p50k_base",
        " \n\n  \t x   \n ",
        "220 628 50257 197 2124 50258 198 220",
    ),
    (
        "p50k_base",
        "a\u{fffd}\u{fffd}b \u{200b}\u{feff}\u{7f}",
        "64 6353 65 20126 171 119 123 221",
    ),
    (
        "p50k_edit",
        "fn main() { println!(\"{}\", 0xFF); }\r\n\treturn;",
        "22184 1388 3419 1391 44872 0 7203 90 92 1600 657 87 5777 1776 1782 201 198 197 7783 26",
    ),
    (
        "p50k_edit",
        "I'LL don't x'd  WE'VE 'S",
        "40 6 3069 836 470 2124 1549 220 12887 6 6089 705 50",
    ),
    (
        "p50k_edit",
        "\u{4e16}\u{754c}\u{3053}\u{3093}\u{306b}\u{3061}\u{306f} \u{c548}\u{b155} \u{645}\u{631}\u{62d}\u{628}\u{627}",
        "10310 244 45911 234 46036 22174 28618 2515 94 31676 23821 243 230 167 227 243 47048 26897 148 255 39848 12919",
    ),
    (
        "p50k_edit",
        "\u{1f642}\u{1f469}\u{200d}\u{1f469}\u{200d}\u{1f467} e\u{301} \u{a0}\u{2003}\u{3000}x",
        "8582 25081 41840 102 447 235 41840 102 447 235 41840 100 304 136 223 5624 447 225 5099 222 87",
    ),
    (
        "p50k_edit",
        "<|endoftext|><|fim_prefix|> <|endofprompt|>",
        "27 91 437 1659 5239 91 6927 91 69 320 62 40290 91 29 1279 91 437 1659 16963 457 91 29",
    ),
    (
        "p50k_edit",
        "12345678 \u{bd}\u{663}\u{664}\u{2167} 1.5e-3",
        "10163 2231 30924 25208 149 96 149 97 158 227 100 352 13 20 68 12 18",
    ),
    (
        "p50k_edit",
        " \n\n  \t x   \n ",
        "220 628 50257 197 2124 50258 198 220",
    ),
    (
        "p50k_edit",
        "a\u{fffd}\u{fffd}b \u{200b}\u{feff}\u{7f}",
        "64 6353 65 20126 171 119 123 221",
    ),
    (
        "r50k_base",
        "fn main() { println!(\"{}\", 0xFF); }\r\n\treturn;",
        "22184 1388 3419 1391 44872 0 7203 90 92 1600 657 87 5777 1776 1782 201 198 197 7783 26",
    ),
    (
        "r50k_base",
        "I'LL don't x'd  WE'VE 'S",
        "40 6 3069 836 470 2124 1549 220 12887 6 6089 705 50",
    ),
    (
        "r50k_base",
        "\u{4e16}\u{754c}\u{3053}\u{3093}\u{306b}\u{3061}\u{306f} \u{c548}\u{b155} \u{645}\u{631}\u{62d}\u{628}\u{627}",
        "10310 244 45911 234 46036 22174 28618 2515 94 31676 23821 243 230 167 227 243 47048 26897 148 255 39848 12919",
    ),
    (
        "r50k_base",
        "\u{1f642}\u{1f469}\u{200d}\u{1f469}\u{200d}\u{1f467} e\u{301} \u{a0}\u{2003}\u{3000}x",
        "8582 25081 41840 102 447 235 41840 102 447 235 41840 100 304 136 223 5624 447 225 5099 222 87",
    ),
    (
        "r50k_base",
        "<|endoftext|><|fim_prefix|> <|endofprompt|>",
        "27 91 437 1659 5239 91 6927 91 69 320 62 40290 91 29 1279 91 437 1659 16963 457 91 29",
    ),
    (
        "r50k_base",
        "12345678 \u{bd}\u{663}\u{664}\u{2167} 1.5e-3",
        "10163 2231 30924 25208 149 96 149 97 158 227 100 352 13 20 68 12 18",
    ),
    (
        "r50k_base",
        " \n\n  \t x   \n ",
        "220 628 220 220 197 2124 220 220 220 198 220",
    ),
    (
        "r50k_base",
        "a\u{fffd}\u{fffd}b \u{200b}\u{feff}\u{7f}",
        "64 6353 65 20126 171 119 123 221",
    ),
];

#[test]
fn token_ids_and_counts_equal_go() {
    for (encoding, text, ids) in GO_TOKENS {
        let input = format!("{text}\n");
        assert_eq!(
            run(&["encode", "-e", encoding], input.as_bytes()),
            format!("{ids}\n"),
            "{encoding} {text:?}"
        );
        let count = format!("{}\n", ids.split(' ').count());
        assert_eq!(run(&["-e", encoding], input.as_bytes()), count);
        assert_eq!(run(&["count", "-e", encoding], input.as_bytes()), count);
        assert_eq!(
            run(&["decode", "-e", encoding], ids.as_bytes()),
            format!("{text}\n")
        );
    }
}

/// Counts come from the Go implementation.
#[test]
fn very_long_input_is_counted_like_go() {
    for (text, cl100k, o200k) in [
        ("a".repeat(20_000), 2500, 2500),
        (" ".repeat(20_000) + "y", 158, 158),
        ("\n".repeat(20_000), 625, 1250),
        ("é".repeat(20_000), 20000, 20000),
        ("0".repeat(20_000), 6667, 6667),
    ] {
        // One newline is removed from stdin.
        let input = text.clone() + "\n";
        for (encoding, expected) in [("cl100k_base", cl100k), ("o200k_base", o200k)] {
            assert_eq!(
                run(&["count", "-e", encoding], input.as_bytes()),
                format!("{expected}\n"),
                "{encoding} {:?}",
                text.chars().next()
            );
        }
    }
}

#[test]
fn ill_formed_bytes_count_as_replacement_characters() {
    for (input, text) in [
        (&b"\xff"[..], "\u{fffd}"),
        (b"a\xe2\x80 b", "a\u{fffd}\u{fffd} b"),
        (b"\xed\xa0\x80", "\u{fffd}\u{fffd}\u{fffd}"),
        (b"a\xf0\x9f\x99", "a\u{fffd}\u{fffd}\u{fffd}"),
    ] {
        assert_eq!(run(&["encode"], input), run(&["encode", text], b""));
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("latin1");
        std::fs::write(&path, input).unwrap();
        assert_eq!(
            run(&["encode", path.to_str().unwrap()], b""),
            run(&["encode", text], b"")
        );
    }
}

#[test]
fn go_commands_are_at_the_root() {
    assert_eq!(run(&["count", "a", "b"], b""), "2\n");
    assert_eq!(run(&["encode", "Hello, world!"], b""), "9906 11 1917 0\n");
    assert_eq!(
        run(&["decode", "15339", "1917", "0"], b""),
        "hello world!\n"
    );
    assert_eq!(run(&["decode", "100257"], b""), "<|endoftext|>\n");
    assert!(run(&["models"], b"").starts_with(
        "Available Models and Encodings:\n\nEncoding: o200k_base\n  - gpt-4o\n  - gpt-4.1\n"
    ));
    let models = run(&["models"], b"");
    for line in [
        "Encoding: cl100k_base\n  - gpt-4\n  - gpt-3.5-turbo\n  - text-embedding-ada-002\n  - text-embedding-3-small\n  - text-embedding-3-large\n\n",
        "Encoding: p50k_base\n  - text-davinci-002\n  - text-davinci-003\n  - code-davinci-002\n  - code-cushman-001\n\n",
        "Encoding: r50k_base\n  - davinci\n  - curie\n  - babbage\n  - ada\n\n",
        "\nAvailable Encodings:\n",
        "  - cl100k_base   (used by GPT-4 and GPT-3.5-turbo)\n",
    ] {
        assert!(models.contains(line), "{line:?} in {models}");
    }
    for command in ["count", "encode", "decode"] {
        assert_eq!(run_as(&[command], b"", true, Mode::Human).0, 1);
    }
}

#[test]
fn only_the_first_word_selects_a_command() {
    for (args, expected) in [
        (&["foo", "count", "bar"][..], "3\n"),
        (&["please", "encode"], "2\n"),
        (&["hello", "help"], "2\n"),
        (&["hello", "-m", "gpt-4o", "count"], "2\n"),
        (&["--", "count"], "1\n"),
        (&["text"], "1\n"),
        (&["token", "model"], "2\n"),
        (&["text", "count", "x"], "3\n"),
    ] {
        assert_eq!(run(args, b""), expected, "{args:?}");
    }
}

#[test]
fn flags_follow_go_precedence() {
    // cl100k_base encodes this as 8 tokens and o200k_base as 4.
    let text = "世界こんにちは안녕";
    for args in [
        &["-m", "gpt-4o", text][..],
        &["-m", "gpt-4o", "count", text],
        &["-e", "o200k_base", "count", text],
        &["count", text, "-m", "gpt-4o"],
        &["count", "-e", "p50k_base", "-m", "gpt-4o", text],
        &["-e", "p50k_base", "count", "-e", "o200k_base", text],
        &["-m", "gpt-4", "-m", "gpt-4o", text],
        &["-m", "", "-e", "o200k_base", text],
        &["-mgpt-4o", text],
        &["--model=gpt-4o", text],
    ] {
        assert_eq!(run(args, b""), "4\n", "{args:?}");
    }
    assert_eq!(run(&["count", text], b""), "8\n");
    assert_eq!(run(&["-f", "", text], b""), "8\n");
    let empty = run_as(&["-e", "", text], b"", false, Mode::Human);
    assert_eq!((empty.0, empty.1.as_slice()), (1, &b""[..]));

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("text");
    std::fs::write(&path, text).unwrap();
    let path = path.to_str().unwrap();
    assert_eq!(run(&["-f", path, "count"], b"ignored"), "8\n");
    assert_eq!(run(&["-f", path], b""), "8\n");
    let (code, out, _) = run_as(&["-f", path], b"", true, Mode::Human);
    assert_eq!((code, out), (0, b"8\n".to_vec()));
}

#[test]
fn text_that_is_not_a_path_is_inline_input() {
    let long = "word ".repeat(2_000);
    assert_eq!(run(&[&long], b""), "2001\n");
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("file");
    std::fs::write(&file, "x").unwrap();
    let below_file = format!("{}/more", file.display());
    assert_eq!(
        run(&["count", &below_file], b""),
        run(&["count"], below_file.as_bytes())
    );
}

#[test]
fn every_go_model_resolves_to_the_same_encoding() {
    for (encoding, models) in [
        ("o200k_base", &["gpt-4o", "gpt-4o-2024-05-13"][..]),
        (
            "cl100k_base",
            &[
                "gpt-4",
                "gpt-4-0314",
                "gpt-4-32k",
                "gpt-3.5-turbo",
                "gpt-3.5-turbo-0301",
                "text-embedding-ada-002",
                "text-embedding-3-large",
                "text-embedding-3-small",
            ],
        ),
        (
            "p50k_base",
            &[
                "text-davinci-003",
                "text-davinci-002",
                "code-davinci-002",
                "code-davinci-001",
                "code-cushman-002",
                "code-cushman-001",
                "davinci-codex",
                "cushman-codex",
            ],
        ),
        (
            "p50k_edit",
            &["text-davinci-edit-001", "code-davinci-edit-001"],
        ),
        (
            "r50k_base",
            &[
                "text-davinci-001",
                "text-curie-001",
                "text-babbage-001",
                "text-ada-001",
                "davinci",
                "curie",
                "babbage",
                "ada",
                "text-similarity-davinci-001",
                "text-similarity-curie-001",
                "text-similarity-babbage-001",
                "text-similarity-ada-001",
                "text-search-davinci-doc-001",
                "text-search-curie-doc-001",
                "text-search-babbage-doc-001",
                "text-search-ada-doc-001",
                "code-search-babbage-code-001",
                "code-search-ada-code-001",
            ],
        ),
    ] {
        for model in models {
            // The token runs of four spaces and the FIM ID separate the encodings.
            for text in ["x\n        世界こんにちは", "    return <|fim_prefix|>"] {
                assert_eq!(
                    run(&["encode", "-m", model, text], b""),
                    run(&["encode", "-e", encoding, text], b""),
                    "{model}"
                );
            }
            let fim = |flag: &str, value: &str| {
                let (code, out, _) =
                    run_as(&["decode", flag, value, "50281"], b"", false, Mode::Human);
                (code, out)
            };
            assert_eq!(fim("-m", model), fim("-e", encoding), "{model}");
        }
    }
}

#[test]
fn whitespace_runs_beyond_the_regex_limit_are_reported() {
    let run_of = |length: usize| " ".repeat(length) + "y";
    assert_eq!(run(&[], run_of(900_000).as_bytes()), "7033\n");
    let (code, out, err) = run_as(
        &["encode"],
        run_of(1_100_000).as_bytes(),
        false,
        Mode::Human,
    );
    assert_eq!((code, out.as_slice()), (1, &b""[..]));
    assert_eq!(err.lines().count(), 1, "{err}");
    assert!(err.contains("whitespace"), "{err}");
}
