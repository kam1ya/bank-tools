use crate::{AppError, Transaction, TransactionKind};
use std::io::{BufWriter, Write};
use std::str::FromStr;

/// Reads delimited transactions from an iterator of lines, ignoring trailing
/// empty lines and rejecting empty lines in the middle of the data.
pub(super) fn read_delimited(
    lines: impl Iterator<Item = std::io::Result<String>>,
    delimiter: char,
    start_line: usize,
) -> Result<Vec<Transaction>, AppError> {
    let mut transactions = Vec::new();
    let mut first_empty_line: Option<usize> = None;

    for (offset, line_result) in lines.enumerate() {
        let line_num = start_line + offset;
        let line = line_result?;

        if line.trim().is_empty() {
            if first_empty_line.is_none() {
                first_empty_line = Some(line_num);
            }
            continue;
        }

        if let Some(empty_line) = first_empty_line {
            return Err(AppError::Parse {
                line: empty_line,
                message: "unexpected empty line in the middle of data".to_owned(),
            });
        }

        let tx = parse_transaction(&line, delimiter, line_num)?;
        transactions.push(tx);
    }

    Ok(transactions)
}

/// Parses a single transaction line without allocating a `Vec` for fields.
pub(super) fn parse_transaction(
    line: &str,
    delimiter: char,
    line_num: usize,
) -> Result<Transaction, AppError> {
    let mut fields = line.split(delimiter);

    let date = next_field(&mut fields, "date", line_num)?.trim();
    validate_date(date, line_num)?;

    let category = next_field(&mut fields, "category", line_num)?.trim();
    if category.is_empty() {
        return Err(AppError::Parse {
            line: line_num,
            message: "category field must not be empty".to_owned(),
        });
    }

    let kind_raw = next_field(&mut fields, "kind", line_num)?.trim();
    let kind = TransactionKind::from_str(kind_raw).map_err(|err| AppError::Parse {
        line: line_num,
        message: err.to_string(),
    })?;

    let amount_raw = next_field(&mut fields, "amount", line_num)?.trim();
    let amount = amount_raw.parse::<i64>().map_err(|err| AppError::Parse {
        line: line_num,
        message: format!("invalid amount '{amount_raw}': {err}"),
    })?;

    if fields.next().is_some() {
        return Err(AppError::Parse {
            line: line_num,
            message: "expected 4 fields, found more".to_owned(),
        });
    }

    Ok(Transaction::new(date, category, kind, amount))
}

/// Writes transactions in delimited format using buffered output.
pub(super) fn write_delimited<W: Write>(
    writer: W,
    transactions: &[Transaction],
    delimiter: char,
    header: Option<&str>,
) -> Result<(), AppError> {
    let mut writer = BufWriter::new(writer);

    if let Some(h) = header {
        writeln!(writer, "{h}")?;
    }

    for tx in transactions {
        writeln!(
            writer,
            "{}{delimiter}{}{delimiter}{}{delimiter}{}",
            tx.date, tx.category, tx.kind, tx.amount
        )?;
    }

    writer.flush()?;
    Ok(())
}

fn next_field<'a>(
    fields: &mut std::str::Split<'a, char>,
    name: &str,
    line_num: usize,
) -> Result<&'a str, AppError> {
    fields.next().ok_or_else(|| AppError::Parse {
        line: line_num,
        message: format!("missing field: {name}"),
    })
}

fn validate_date(date: &str, line_num: usize) -> Result<(), AppError> {
    let bytes = date.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return Err(AppError::Parse {
            line: line_num,
            message: format!("invalid date '{date}': expected YYYY-MM-DD"),
        });
    }

    let year = date[0..4].parse::<u16>().map_err(|_| AppError::Parse {
        line: line_num,
        message: format!("invalid year in date '{date}'"),
    })?;
    let month = date[5..7].parse::<u8>().map_err(|_| AppError::Parse {
        line: line_num,
        message: format!("invalid month in date '{date}'"),
    })?;
    let day = date[8..10].parse::<u8>().map_err(|_| AppError::Parse {
        line: line_num,
        message: format!("invalid day in date '{date}'"),
    })?;

    if year == 0 || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return Err(AppError::Parse {
            line: line_num,
            message: format!("date out of range: '{date}'"),
        });
    }

    Ok(())
}