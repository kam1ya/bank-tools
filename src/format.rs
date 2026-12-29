mod bin;
mod common;
mod csv;
mod text;

use crate::{AppError, Transaction};
use std::io::{Read, Write};
use std::{fmt, str};

/// Supported serialization formats for transaction records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// Comma-separated values format with a header row.
    Csv,
    /// Semicolon-separated plain text format without a header.
    Text,
    /// Custom binary format.
    Bin,
}

impl fmt::Display for Format {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Csv => "csv",
            Self::Text => "text",
            Self::Bin => "bin",
        };
        write!(f, "{s}")
    }
}

impl str::FromStr for Format {
    type Err = AppError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "csv" => Ok(Self::Csv),
            "text" => Ok(Self::Text),
            "bin" => Ok(Self::Bin),
            other => Err(AppError::UnknownFormat(other.to_owned())),
        }
    }
}

impl Format {
    /// Reads all transactions from the given reader using this format.
    ///
    /// # Errors
    ///
    /// Returns an [`AppError`] if reading from the stream fails or if the input
    /// data does not match the format specification.
    pub fn read_transactions<R: Read>(self, reader: R) -> Result<Vec<Transaction>, AppError> {
        match self {
            Self::Csv => csv::read_transactions(reader),
            Self::Text => text::read_transactions(reader),
            Self::Bin => bin::read_transactions(reader),
        }
    }

    /// Writes all transactions to the given writer using this format.
    ///
    /// # Errors
    ///
    /// Returns an [`AppError`] if writing to the stream fails or if any record
    /// cannot be encoded in this format (for example, exceeds binary length limits).
    pub fn write_transactions<W: Write>(
        self,
        writer: W,
        transactions: &[Transaction],
    ) -> Result<(), AppError> {
        match self {
            Self::Csv => csv::write_transactions(writer, transactions),
            Self::Text => text::write_transactions(writer, transactions),
            Self::Bin => bin::write_transactions(writer, transactions),
        }
    }
}
