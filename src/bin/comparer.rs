use std::env;
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::process::ExitCode;
use std::str::FromStr;

use bank_tools::{Format, compare};

struct Args {
    file1: PathBuf,
    format1: Format,
    file2: PathBuf,
    format2: Format,
}

fn main() -> ExitCode {
    match run(env::args().skip(1)) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(err) => {
            eprintln!("Error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(raw_args: impl IntoIterator<Item = String>) -> Result<bool, String> {
    let args = parse_args(raw_args)?;

    let file1 = File::open(&args.file1)
        .map_err(|err| format!("failed to open '{}': {err}", args.file1.display()))?;
    let file2 = File::open(&args.file2)
        .map_err(|err| format!("failed to open '{}': {err}", args.file2.display()))?;

    let left = args
        .format1
        .read_transactions(BufReader::new(file1))
        .map_err(|err| format!("failed to read '{}': {err}", args.file1.display()))?;
    let right = args
        .format2
        .read_transactions(BufReader::new(file2))
        .map_err(|err| format!("failed to read '{}': {err}", args.file2.display()))?;

    match compare(&left, &right) {
        None => {
            println!("Transactions match ({} records).", left.len());
            Ok(true)
        }
        Some(diff) => {
            println!("Transactions differ: {diff}");
            Ok(false)
        }
    }
}

fn parse_args(raw_args: impl IntoIterator<Item = String>) -> Result<Args, String> {
    let mut file1: Option<PathBuf> = None;
    let mut format1: Option<Format> = None;
    let mut file2: Option<PathBuf> = None;
    let mut format2: Option<Format> = None;

    let mut iter = raw_args.into_iter();
    while let Some(flag) = iter.next() {
        match flag.as_str() {
            "--file1" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for '--file1'".to_owned())?;
                file1 = Some(PathBuf::from(value));
            }
            "--format1" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for '--format1'".to_owned())?;
                format1 = Some(Format::from_str(&value).map_err(|err| err.to_string())?);
            }
            "--file2" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for '--file2'".to_owned())?;
                file2 = Some(PathBuf::from(value));
            }
            "--format2" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for '--format2'".to_owned())?;
                format2 = Some(Format::from_str(&value).map_err(|err| err.to_string())?);
            }
            other => {
                return Err(format!(
                    "unknown argument '{other}'. Usage: --file1 <path> --format1 <csv|text|bin> --file2 <path> --format2 <csv|text|bin>"
                ));
            }
        }
    }

    let file1 = file1.ok_or_else(|| "missing required flag '--file1'".to_owned())?;
    let format1 = format1.ok_or_else(|| "missing required flag '--format1'".to_owned())?;
    let file2 = file2.ok_or_else(|| "missing required flag '--file2'".to_owned())?;
    let format2 = format2.ok_or_else(|| "missing required flag '--format2'".to_owned())?;

    Ok(Args {
        file1,
        format1,
        file2,
        format2,
    })
}
