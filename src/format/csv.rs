use crate::format::common::{read_delimited, write_delimited};
use crate::{AppError, Transaction};
use std::io::{BufRead, BufReader, Read, Write};

const CSV_HEADER: &str = "date,category,kind,amount";

/// Reads transactions in CSV format from the given reader.
///
/// Expects the strict header `date,category,kind,amount`.
pub(super) fn read_transactions<R: Read>(reader: R) -> Result<Vec<Transaction>, AppError> {
    let mut lines = BufReader::new(reader).lines();

    let header = match lines.next() {
        Some(line_result) => line_result?,
        None => return Err(AppError::InvalidHeader(String::new())),
    };

    if header.trim() != CSV_HEADER {
        return Err(AppError::InvalidHeader(header));
    }

    read_delimited(lines, ',', 2)
}

/// Writes transactions in CSV format to the given writer.
pub(super) fn write_transactions<W: Write>(
    writer: W,
    transactions: &[Transaction],
) -> Result<(), AppError> {
    write_delimited(writer, transactions, ',', Some(CSV_HEADER))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use std::io::Cursor;

    use super::*;
    use crate::model::TransactionKind;

    #[test]
    fn round_trip_csv() {
        let txs = vec![
            Transaction::new("2026-04-01", "salary", TransactionKind::Income, 120_000),
            Transaction::new("2026-04-02", "rent", TransactionKind::Expense, 40_000),
        ];

        let mut buf = Vec::new();
        write_transactions(&mut buf, &txs).unwrap();

        let parsed = read_transactions(Cursor::new(buf)).unwrap();
        assert_eq!(parsed, txs);
    }

    #[test]
    fn header_only_returns_empty_vec() {
        let input = "date,category,kind,amount\n";
        let parsed = read_transactions(Cursor::new(input)).unwrap();
        assert_eq!(parsed, []);
    }

    #[test]
    fn trailing_empty_lines_are_ignored() {
        let input = "date,category,kind,amount\n2026-04-01,salary,income,100\n\n  \n";
        let parsed = read_transactions(Cursor::new(input)).unwrap();
        assert_eq!(parsed.len(), 1);
    }

    #[test]
    fn invalid_header_returns_error() {
        let input = "wrong,header,here,now\n";
        assert!(read_transactions(Cursor::new(input)).is_err());
    }

    #[test]
    fn empty_line_in_middle_returns_error() {
        let input = "date,category,kind,amount\n2026-04-01,salary,income,100\n\n2026-04-02,rent,expense,50\n";
        assert!(read_transactions(Cursor::new(input)).is_err());
    }

    #[test]
    fn wrong_field_count_returns_error() {
        let input = "date,category,kind,amount\n2026-04-01,salary,income\n";
        assert!(read_transactions(Cursor::new(input)).is_err());
    }

    #[test]
    fn empty_date_or_category_returns_error() {
        let bad_date = "date,category,kind,amount\n,salary,income,100\n";
        let bad_cat = "date,category,kind,amount\n2026-04-01,,income,100\n";
        assert!(read_transactions(Cursor::new(bad_date)).is_err());
        assert!(read_transactions(Cursor::new(bad_cat)).is_err());
    }

    #[test]
    fn invalid_kind_returns_error() {
        let input = "date,category,kind,amount\n2026-04-01,salary,bonus,100\n";
        assert!(read_transactions(Cursor::new(input)).is_err());
    }

    #[test]
    fn invalid_amount_returns_error() {
        let input = "date,category,kind,amount\n2026-04-01,salary,income,not_a_number\n";
        assert!(read_transactions(Cursor::new(input)).is_err());
    }
}
