use crate::AppError;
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
            Format::Csv => "csv",
            Format::Text => "text",
            Format::Bin => "bin",
        };
        write!(f, "{s}")
    }
}

impl str::FromStr for Format {
    type Err = AppError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "csv" => Ok(Format::Csv),
            "text" => Ok(Format::Text),
            "bin" => Ok(Format::Bin),
            other => Err(AppError::UnknownFormat(other.to_owned())),
        }
    }
}
