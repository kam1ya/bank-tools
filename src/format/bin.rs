use crate::{AppError, Transaction, TransactionKind};
use std::io::{BufWriter, Read, Write};

const MAGIC: &[u8; 4] = b"BKTL";

fn read_string<R: Read>(reader: &mut R, field: &'static str) -> Result<String, AppError> {
    let mut len_bytes = [0u8; 2];
    reader.read_exact(&mut len_bytes)?;
    let len = u16::from_be_bytes(len_bytes) as usize;

    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf)?;

    String::from_utf8(buf).map_err(|source| AppError::InvalidUtf8 { field, source })
}

fn write_string<W: Write>(
    writer: &mut W,
    value: &str,
    field: &'static str,
) -> Result<(), AppError> {
    let len = u16::try_from(value.len()).map_err(|_| AppError::Parse {
        line: 0,
        message: format!("field '{field}' exceeds maximum u16 length"),
    })?;
    writer.write_all(&len.to_be_bytes())?;
    writer.write_all(value.as_bytes())?;
    Ok(())
}

/// Reads transactions in  binary format from the given reader.
pub(super) fn read_transactions<R: Read>(mut reader: R) -> Result<Vec<Transaction>, AppError> {
    // Header: magic + count
    let mut magic = [0u8; 4];
    reader.read_exact(&mut magic)?;
    if &magic != MAGIC {
        return Err(AppError::InvalidMagic(magic));
    }

    let mut count_bytes = [0u8; 4];
    reader.read_exact(&mut count_bytes)?;
    let count = u32::from_be_bytes(count_bytes) as usize;

    // Body: read exactly `count` records
    let mut transactions = Vec::with_capacity(count);
    for _ in 0..count {
        let date = read_string(&mut reader, "date")?;
        let category = read_string(&mut reader, "category")?;

        let mut kind_byte = [0u8; 1];
        reader.read_exact(&mut kind_byte)?;
        let kind = match kind_byte[0] {
            0 => TransactionKind::Income,
            1 => TransactionKind::Expense,
            other => return Err(AppError::InvalidKindByte(other)),
        };

        let mut amount_bytes = [0u8; 8];
        reader.read_exact(&mut amount_bytes)?;
        let amount = i64::from_be_bytes(amount_bytes);

        transactions.push(Transaction::new(date, category, kind, amount));
    }

    // Strict EOF check: reject any unexpected trailing bytes
    let mut extra = [0u8; 1];
    if reader.read(&mut extra)? != 0 {
        return Err(AppError::TrailingBytes);
    }

    Ok(transactions)
}

/// Writes transactions in binary format to the given writer.
pub(super) fn write_transactions<W: Write>(
    writer: W,
    transactions: &[Transaction],
) -> Result<(), AppError> {
    let mut writer = BufWriter::new(writer);

    writer.write_all(MAGIC)?;
    let count = u32::try_from(transactions.len()).map_err(|_| AppError::Parse {
        line: 0,
        message: "too many transactions for u32 count".to_owned(),
    })?;
    writer.write_all(&count.to_be_bytes())?;

    for tx in transactions {
        write_string(&mut writer, &tx.date, "date")?;
        write_string(&mut writer, &tx.category, "category")?;

        let kind_byte = match tx.kind {
            TransactionKind::Income => 0u8,
            TransactionKind::Expense => 1u8,
        };
        writer.write_all(&[kind_byte])?;
        writer.write_all(&tx.amount.to_be_bytes())?;
    }

    writer.flush()?;
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use std::io::Cursor;

    use super::*;
    use crate::model::TransactionKind;

    #[test]
    fn round_trip_bin() {
        // Given
        let txs = vec![
            Transaction::new("2026-04-01", "salary", TransactionKind::Income, 120_000),
            Transaction::new("2026-04-02", "rent", TransactionKind::Expense, 40_000),
        ];
        let mut buf = Vec::new();

        // When
        write_transactions(&mut buf, &txs).unwrap();
        let parsed = read_transactions(Cursor::new(buf)).unwrap();

        // Then
        assert_eq!(parsed, txs);
    }

    #[test]
    fn empty_list_round_trip() {
        // Given
        let mut buf = Vec::new();

        // When
        write_transactions(&mut buf, &[]).unwrap();
        let parsed = read_transactions(Cursor::new(&buf)).unwrap();

        // Then
        assert_eq!(buf.len(), 8);
        assert_eq!(&buf[0..4], MAGIC);
        assert_eq!(u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]), 0);
        assert_eq!(parsed, []);
    }

    #[test]
    fn invalid_magic_returns_error() {
        // Given
        let mut data = Vec::new();
        data.extend_from_slice(b"NOPE");
        data.extend_from_slice(&0u32.to_be_bytes());

        // When
        let result = read_transactions(Cursor::new(data));

        // Then
        assert!(result.is_err());
    }

    #[test]
    fn truncated_input_returns_error() {
        // Given
        let mut data = Vec::new();
        data.extend_from_slice(MAGIC);
        data.extend_from_slice(&1u32.to_be_bytes());

        // When
        let result = read_transactions(Cursor::new(data));

        // Then
        assert!(result.is_err());
    }

    #[test]
    fn trailing_bytes_return_error() {
        // Given
        let mut buf = Vec::new();
        write_transactions(&mut buf, &[]).unwrap();
        buf.push(0xFF);

        // When
        let result = read_transactions(Cursor::new(buf));

        // Then
        assert!(result.is_err());
    }

    #[test]
    fn invalid_kind_byte_returns_error() {
        // Given
        let mut data = Vec::new();
        data.extend_from_slice(MAGIC);
        data.extend_from_slice(&1u32.to_be_bytes());

        write_string(&mut data, "2026-04-01", "date").unwrap();
        write_string(&mut data, "salary", "category").unwrap();

        // Invalid kind byte (only 0 and 1 are allowed)
        data.push(9);
        data.extend_from_slice(&100i64.to_be_bytes());

        // When
        let result = read_transactions(Cursor::new(data));

        // Then
        assert!(result.is_err());
    }
}
