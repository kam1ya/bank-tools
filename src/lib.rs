use std::fmt;
use std::io::{Read, Write};

mod error;
mod format;
mod model;

pub use error::AppError;
pub use format::Format;
pub use model::{Transaction, TransactionKind};

/// Describes the first difference found between two transaction slices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Difference {
    /// The two slices contain a different number of transactions.
    Length {
        /// Number of transactions in the first slice.
        left: usize,
        /// Number of transactions in the second slice.
        right: usize,
    },
    /// A transaction field differs at the given 0-based index.
    Field {
        /// 0-based position of the first differing transaction.
        index: usize,
        /// Name of the differing field.
        field: &'static str,
        /// Value from the first slice.
        left: String,
        /// Value from the second slice.
        right: String,
    },
}

impl fmt::Display for Difference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length { left, right } => {
                write!(f, "Transaction count mismatch: {left} != {right}")
            }
            Self::Field {
                index,
                field,
                left,
                right,
            } => {
                write!(
                    f,
                    "Transactions differ at position {}: {field}: {left} != {right}",
                    index + 1
                )
            }
        }
    }
}

/// Converts transactions from one format to another via the internal model.
///
/// # Errors
///
/// Returns an [`AppError`] if reading from `reader`, parsing the input,
/// or writing to `writer` fails.
pub fn convert<R: Read, W: Write>(
    reader: R,
    writer: W,
    from: Format,
    to: Format,
) -> Result<(), AppError> {
    let transactions = from.read_transactions(reader)?;
    to.write_transactions(writer, &transactions)
}

/// Compares two transaction slices element by element and returns the first difference, if any.
#[must_use]
pub fn compare(left: &[Transaction], right: &[Transaction]) -> Option<Difference> {
    for (index, (l, r)) in left.iter().zip(right.iter()).enumerate() {
        if l.date != r.date {
            return Some(Difference::Field {
                index,
                field: "date",
                left: l.date.clone(),
                right: r.date.clone(),
            });
        }
        if l.category != r.category {
            return Some(Difference::Field {
                index,
                field: "category",
                left: l.category.clone(),
                right: r.category.clone(),
            });
        }
        if l.kind != r.kind {
            return Some(Difference::Field {
                index,
                field: "kind",
                left: l.kind.to_string(),
                right: r.kind.to_string(),
            });
        }
        if l.amount != r.amount {
            return Some(Difference::Field {
                index,
                field: "amount",
                left: l.amount.to_string(),
                right: r.amount.to_string(),
            });
        }
    }

    if left.len() != right.len() {
        return Some(Difference::Length {
            left: left.len(),
            right: right.len(),
        });
    }

    None
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use std::io::Cursor;

    use super::*;

    fn sample_transactions() -> Vec<Transaction> {
        vec![
            Transaction::new("2026-04-01", "salary", TransactionKind::Income, 120_000),
            Transaction::new("2026-04-02", "rent", TransactionKind::Expense, 40_000),
        ]
    }

    #[test]
    fn convert_matrix_preserves_transactions() {
        // Given
        let formats = [Format::Csv, Format::Text, Format::Bin];
        let original = sample_transactions();

        for from in formats {
            let mut input = Vec::new();
            from.write_transactions(&mut input, &original).unwrap();

            for to in formats {
                let mut output = Vec::new();

                // When
                convert(Cursor::new(&input), &mut output, from, to).unwrap();
                let round_tripped = to.read_transactions(Cursor::new(output)).unwrap();

                // Then
                assert_eq!(round_tripped, original);
            }
        }
    }

    #[test]
    fn compare_equal_slices_returns_none() {
        // Given
        let left = sample_transactions();
        let right = sample_transactions();

        // When
        let diff = compare(&left, &right);

        // Then
        assert_eq!(diff, None);
    }

    #[test]
    fn compare_reports_first_field_difference() {
        // Given
        let left = sample_transactions();
        let mut right = sample_transactions();
        right[1].amount = 45_000;

        // When
        let diff = compare(&left, &right);

        // Then
        assert_eq!(
            diff,
            Some(Difference::Field {
                index: 1,
                field: "amount",
                left: "40000".to_owned(),
                right: "45000".to_owned(),
            })
        );
    }

    #[test]
    fn compare_reports_length_mismatch() {
        // Given
        let left = sample_transactions();
        let right = vec![left[0].clone()];

        // When
        let diff = compare(&left, &right);

        // Then
        assert_eq!(diff, Some(Difference::Length { left: 2, right: 1 }));
    }
}
