use std::env;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::str::FromStr;

use bank_tools::{Format, convert};

struct Args {
    from: Format,
    to: Format,
    input: Option<PathBuf>,
    output: Option<PathBuf>,
}

fn main() -> ExitCode {
    if let Err(err) = run(env::args().skip(1)) {
        eprintln!("Error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run(raw_args: impl IntoIterator<Item = String>) -> Result<(), String> {
    let args = parse_args(raw_args)?;

    let writer: Box<dyn Write> = if let Some(path) = args.output {
        let file = File::create(&path)
            .map_err(|err| format!("failed to create output file '{}': {err}", path.display()))?;
        Box::new(BufWriter::new(file))
    } else {
        let stdout = io::stdout();
        Box::new(BufWriter::new(stdout.lock()))
    };

    if let Some(path) = args.input {
        let file = File::open(&path)
            .map_err(|err| format!("failed to open input file '{}': {err}", path.display()))?;
        let reader = BufReader::new(file);
        convert(reader, writer, args.from, args.to).map_err(|err| err.to_string())
    } else {
        let stdin = io::stdin();
        let reader = BufReader::new(stdin.lock());
        convert(reader, writer, args.from, args.to).map_err(|err| err.to_string())
    }
}

fn parse_args(raw_args: impl IntoIterator<Item = String>) -> Result<Args, String> {
    let mut from: Option<Format> = None;
    let mut to: Option<Format> = None;
    let mut input: Option<PathBuf> = None;
    let mut output: Option<PathBuf> = None;

    let mut iter = raw_args.into_iter();
    while let Some(flag) = iter.next() {
        match flag.as_str() {
            "--from" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for '--from'".to_owned())?;
                from = Some(Format::from_str(&value).map_err(|err| err.to_string())?);
            }
            "--to" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for '--to'".to_owned())?;
                to = Some(Format::from_str(&value).map_err(|err| err.to_string())?);
            }
            "--input" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for '--input'".to_owned())?;
                input = Some(PathBuf::from(value));
            }
            "--output" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for '--output'".to_owned())?;
                output = Some(PathBuf::from(value));
            }
            other => {
                return Err(format!(
                    "unknown argument '{other}'. Usage: --from <csv|text|bin> --to <csv|text|bin> [--input <path>] [--output <path>]"
                ));
            }
        }
    }

    let from = from.ok_or_else(|| "missing required flag '--from'".to_owned())?;
    let to = to.ok_or_else(|| "missing required flag '--to'".to_owned())?;

    Ok(Args {
        from,
        to,
        input,
        output,
    })
}
