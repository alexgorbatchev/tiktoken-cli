use anyhow::{Context, Result, bail};
use cli_command_kit::{
    HelpOptions, Mode,
    clap::{
        Arg, ArgAction, ArgMatches, Command,
        builder::{OsStringValueParser, TypedValueParser as _},
    },
};
use std::{
    ffi::OsString,
    io::{Read, Write},
    path::{Path, PathBuf},
};
use tiktoken_rs::{
    CoreBPE,
    tokenizer::{Tokenizer, get_tokenizer},
};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const ENCODINGS: &[(&str, Tokenizer, &str)] = &[
    (
        "o200k_base",
        Tokenizer::O200kBase,
        "used by GPT-5, GPT-4.1, and GPT-4o models",
    ),
    (
        "o200k_harmony",
        Tokenizer::O200kHarmony,
        "used by gpt-oss models",
    ),
    (
        "cl100k_base",
        Tokenizer::Cl100kBase,
        "used by GPT-4 and GPT-3.5-turbo",
    ),
    ("p50k_base", Tokenizer::P50kBase, "used by Codex models"),
    ("p50k_edit", Tokenizer::P50kEdit, "used by edit models"),
    ("r50k_base", Tokenizer::R50kBase, "used by GPT-3 models"),
    ("gpt2", Tokenizer::Gpt2, "used by GPT-2 models"),
];
const MODELS: &[&str] = &[
    "gpt-4o",
    "gpt-4.1",
    "gpt-4.5-preview",
    "gpt-5",
    "gpt-oss-20b",
    "gpt-oss-120b",
    "gpt-4",
    "gpt-3.5-turbo",
    "text-embedding-ada-002",
    "text-embedding-3-small",
    "text-embedding-3-large",
    "text-davinci-002",
    "text-davinci-003",
    "code-davinci-002",
    "code-cushman-001",
    "text-davinci-edit-001",
    "code-davinci-edit-001",
    "davinci",
    "curie",
    "babbage",
    "ada",
    "gpt2",
];

fn data_args(command: Command) -> Command {
    command
        .args_override_self(true)
        .arg(
            Arg::new("model")
                .long("model")
                .short('m')
                .help("Model name; takes precedence over encoding"),
        )
        .arg(
            Arg::new("encoding")
                .long("encoding")
                .short('e')
                .default_value("cl100k_base")
                .help("Encoding name"),
        )
        .arg(
            Arg::new("file")
                .long("file")
                .short('f')
                .value_parser(OsStringValueParser::new().map(PathBuf::from))
                .help("Read input from this file"),
        )
        .arg(
            Arg::new("INPUT")
                .num_args(0..)
                .value_parser(cli_command_kit::clap::value_parser!(OsString))
                .allow_negative_numbers(true)
                .help("Inline input or a single existing file"),
        )
}

fn version_arg() -> Arg {
    Arg::new("version")
        .long("version")
        .short('V')
        .action(ArgAction::SetTrue)
        .exclusive(true)
        .help("Print the raw version")
}

pub fn command() -> Command {
    data_args(Command::new("tiktoken").about("Count, encode, and decode tokens offline"))
        .arg(version_arg())
        .subcommand(data_args(
            Command::new("count").about("Count tokens in the given text or file"),
        ))
        .subcommand(data_args(
            Command::new("encode").about("Encode text or a file to token IDs"),
        ))
        .subcommand(data_args(
            Command::new("decode").about("Decode token IDs back to original bytes"),
        ))
        .subcommand(Command::new("models").about("List available models and their encodings"))
        .subcommand(Command::new("version").about("Print the raw version"))
}

/// Parse `args`, selecting a subcommand only when it is the first positional
/// argument. Later words, such as those in `tiktoken please count me`, are text.
fn parse(
    root: &mut Command,
    args: &[OsString],
) -> Result<ArgMatches, cli_command_kit::clap::Error> {
    root.build();
    let text = data_args(Command::new("tiktoken"))
        .arg(version_arg())
        .try_get_matches_from(args)
        .ok()
        .filter(|matches| {
            matches
                .get_raw("INPUT")
                .and_then(|mut values| values.next())
                .is_some_and(|first| root.find_subcommand(first).is_none())
        });
    match text {
        Some(matches) => Ok(matches),
        None => root.try_get_matches_from_mut(args),
    }
}

pub fn help_options() -> HelpOptions {
    HelpOptions {
        skill: Some(
            cli_command_kit::SkillSource::new("alexgorbatchev/tiktoken-cli", "main")
                .expect("the fixed skill source names a GitHub repository"),
        ),
        ..HelpOptions::default()
    }
}

/// A flag given to the selected command, or else one given before its name.
/// An empty value leaves the flag unset.
fn flag<'a, T>(name: &str, root: &'a ArgMatches, data: &'a ArgMatches) -> Option<&'a T>
where
    T: Clone + Send + Sync + AsRef<std::ffi::OsStr> + 'static,
{
    let given =
        data.value_source(name) == Some(cli_command_kit::clap::parser::ValueSource::CommandLine);
    if given { data } else { root }
        .get_one::<T>(name)
        .filter(|value| !value.as_ref().is_empty())
}

fn resolve(root: &ArgMatches, data: &ArgMatches) -> Result<&'static CoreBPE> {
    if let Some(model) = flag::<String>("model", root, data) {
        return tiktoken_rs::bpe_for_model(model)
            .with_context(|| format!("unknown model {model:?}"));
    }
    let name = flag::<String>("encoding", root, data).map_or("", String::as_str);
    let tokenizer = ENCODINGS
        .iter()
        .find(|(encoding, ..)| *encoding == name)
        .map(|(_, tokenizer, _)| *tokenizer)
        .with_context(|| format!("unknown encoding {name:?}"))?;
    tiktoken_rs::bpe_for_tokenizer(tokenizer)
}

/// Decode UTF-8, replacing every ill-formed byte with U+FFFD.
fn decode(input: &[u8]) -> String {
    let mut text = String::with_capacity(input.len());
    for chunk in input.utf8_chunks() {
        text.push_str(chunk.valid());
        text.extend(chunk.invalid().iter().map(|_| char::REPLACEMENT_CHARACTER));
    }
    text
}

fn read_file(path: &Path) -> Result<String> {
    std::fs::read(path)
        .map(|bytes| decode(&bytes))
        .with_context(|| format!("read {}", cli_command_kit::display_path(path)))
}

/// The file a lone positional names. Text that cannot be a path, for example
/// because it is too long, is inline input rather than an error.
fn positional_file(values: &[&OsString]) -> Result<Option<PathBuf>> {
    use std::io::ErrorKind;
    let [value] = values else {
        return Ok(None);
    };
    let path = Path::new(value);
    match std::fs::metadata(path) {
        Ok(metadata) => Ok((!metadata.is_dir()).then(|| path.to_owned())),
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::NotFound
                    | ErrorKind::NotADirectory
                    | ErrorKind::InvalidFilename
                    | ErrorKind::InvalidInput
            ) =>
        {
            Ok(None)
        }
        Err(error) => {
            Err(error).with_context(|| format!("inspect {}", cli_command_kit::display_path(path)))
        }
    }
}

fn input(
    root: &ArgMatches,
    data: &ArgMatches,
    reader: &mut impl Read,
    terminal: bool,
) -> Result<String> {
    let values = data
        .get_many::<OsString>("INPUT")
        .map(Iterator::collect::<Vec<_>>)
        .unwrap_or_default();
    let mut text = if let Some(path) = flag::<PathBuf>("file", root, data) {
        read_file(path)?
    } else if let Some(path) = positional_file(&values)? {
        read_file(&path)?
    } else if !values.is_empty() {
        return Ok(values
            .into_iter()
            .map(|value| decode(value.as_encoded_bytes()))
            .collect::<Vec<_>>()
            .join(" "));
    } else {
        if terminal {
            bail!("no input provided; pass an argument, --file, or pipe stdin");
        }
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).context("read stdin")?;
        decode(&bytes)
    };
    if text.ends_with('\n') {
        text.pop();
    }
    Ok(text)
}

/// Encode special-token markers as ordinary text. Unlike `encode_ordinary`, this
/// returns the regex engine's backtracking limit as an error instead of panicking.
fn tokenize(bpe: &CoreBPE, text: &str) -> Result<Vec<tiktoken_rs::Rank>> {
    let (ids, _) = bpe
        .encode(text, &std::collections::HashSet::new())
        .context("tokenize text; runs of about a million whitespace characters are unsupported")?;
    Ok(ids)
}

fn catalog(output: &mut impl Write, mode: Mode) -> Result<()> {
    let groups = ENCODINGS.iter().map(|(name, tokenizer, _)| {
        let models = MODELS
            .iter()
            .filter(|model| get_tokenizer(model) == Some(*tokenizer))
            .copied()
            .collect::<Vec<_>>();
        (*name, models)
    });
    if mode == Mode::Agent {
        for (name, models) in groups {
            writeln!(output, "{name}\t{}", models.join(", "))?;
        }
        return Ok(());
    }
    writeln!(output, "Available Models and Encodings:\n")?;
    for (name, models) in groups {
        writeln!(output, "Encoding: {name}")?;
        for model in models {
            writeln!(output, "  - {model}")?;
        }
        writeln!(output)?;
    }
    writeln!(output, "Available Encodings:")?;
    for (name, _, description) in ENCODINGS {
        writeln!(output, "  - {name:<13} ({description})")?;
    }
    Ok(())
}

fn perform(
    matches: &ArgMatches,
    root: &Command,
    options: &HelpOptions,
    reader: &mut impl Read,
    terminal: bool,
    output: &mut impl Write,
    mode: Mode,
) -> Result<()> {
    if matches.subcommand().is_some()
        && (cli_command_kit::write_completion(root, matches, output)?
            || cli_command_kit::write_skill(root, matches, options, output)?)
    {
        return Ok(());
    }
    if matches.get_flag("version") || matches.subcommand_name() == Some("version") {
        writeln!(output, "{VERSION}")?;
        return Ok(());
    }
    let (operation, data) = match matches.subcommand() {
        Some(("models", _)) => return catalog(output, mode),
        Some((operation @ ("count" | "encode" | "decode"), data)) => (operation, data),
        None => ("count", matches),
        _ => unreachable!("clap handles help and rejects unknown commands"),
    };
    if matches.subcommand().is_none()
        && terminal
        && flag::<PathBuf>("file", matches, data).is_none()
        && !data.contains_id("INPUT")
    {
        output.write_all(root.clone().render_help().to_string().as_bytes())?;
        return Ok(());
    }
    let bpe = resolve(matches, data)?;
    let text = input(matches, data, reader, terminal)?;
    match operation {
        "decode" => {
            let ids = text
                .split_whitespace()
                .map(|value| {
                    value
                        .parse::<u32>()
                        .with_context(|| format!("invalid token ID {value:?}"))
                })
                .collect::<Result<Vec<_>>>()?;
            if ids.is_empty() {
                bail!("no token IDs provided");
            }
            let bytes = bpe
                .decode_bytes(&ids)
                .context("invalid token ID for this encoding")?;
            output.write_all(&bytes)?;
            output.write_all(b"\n")?;
        }
        "encode" => {
            let ids = tokenize(bpe, &text)?;
            let line = ids
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" ");
            writeln!(output, "{line}")?;
        }
        "count" => writeln!(output, "{}", tokenize(bpe, &text)?.len())?,
        _ => unreachable!("clap restricts domain operations"),
    }
    Ok(())
}

/// CLI boundary: parsing is native clap; every error is printed once here.
pub fn entry(
    args: impl IntoIterator<Item = OsString>,
    reader: &mut impl Read,
    terminal: bool,
    output: &mut impl Write,
    diagnostics: &mut impl Write,
    mode: Mode,
) -> u8 {
    let options = help_options();
    let mut root =
        cli_command_kit::setup(command(), mode, &options).expect("valid static command tree");
    let args = args.into_iter().collect::<Vec<_>>();
    let result = match parse(&mut root, &args) {
        Ok(matches) => perform(&matches, &root, &options, reader, terminal, output, mode),
        Err(error) if !error.use_stderr() => output
            .write_all(error.to_string().as_bytes())
            .map_err(Into::into),
        Err(error) => {
            let _ = write!(diagnostics, "{error}");
            return 1;
        }
    };
    match result {
        Ok(()) => 0,
        Err(error) => {
            let prefix = if mode == Mode::Agent {
                "ERR:"
            } else {
                "[ERROR]"
            };
            let _ = writeln!(diagnostics, "{prefix} {error:#}");
            1
        }
    }
}
