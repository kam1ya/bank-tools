use crate::format::common::{read_delimited, write_delimited};
use crate::{AppError, Transaction};
use std::io::{BufRead, BufReader, Read, Write};

/// Reads transactions in semicolon-separated text format from the given reader.
pub(super) fn read_transactions<R: Read>(reader: R) -> Result<Vec<Transaction>, AppError> {
    let lines = BufReader::new(reader).lines();
    read_delimited(lines, ';', 1)
}

/// Writes transactions in semicolon-separated text format to the given writer.
pub(super) fn write_transactions<W: Write>(
    writer: W,
    transactions: &[Transaction],
) -> Result<(), AppError> {
    write_delimited(writer, transactions, ';', None)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use std::io::Cursor;

    use super::*;
    use crate::model::TransactionKind;

    #[test]
    fn round_trip_text() {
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
    fn empty_input_returns_empty_vec() {
        let parsed = read_transactions(Cursor::new("")).unwrap();
        assert_eq!(parsed, []);
    }

    #[test]
    fn trailing_empty_lines_are_ignored() {
        let input = "2026-04-01;salary;income;100\n\n";
        let parsed = read_transactions(Cursor::new(input)).unwrap();
        assert_eq!(parsed.len(), 1);
    }

    #[test]
    fn empty_line_in_middle_returns_error() {
        let input = "2026-04-01;salary;income;100\n\n2026-04-02;rent;expense;50\n";
        assert!(read_transactions(Cursor::new(input)).is_err());
    }

    #[test]
    fn invalid_kind_returns_error() {
        let input = "2026-04-01;salary;bonus;100\n";
        assert!(read_transactions(Cursor::new(input)).is_err());
    }

    #[test]
    fn invalid_amount_returns_error() {
        let input = "2026-04-01;salary;income;abc\n";
        assert!(read_transactions(Cursor::new(input)).is_err());
    }
}
