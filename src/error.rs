use std::{error, fmt, io};

/// Errors that can occur while reading, parsing, or writing transactions.
#[derive(Debug)]
pub enum AppError {
    /// An I/O error occurred while reading from or writing to a stream.
    Io(io::Error),
    /// An unsupported or unknown format name was provided.
    UnknownFormat(String),
    /// A parsing error occurred at the given line number.
    Parse {
        /// 1-based line number where the error occurred.
        line: usize,
        /// Human-readable description of the error.
        message: String,
    },
    /// An invalid or unknown transaction kind string was provided.
    InvalidKind(String),
    /// Invalid or missing CSV header.
    InvalidHeader(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::UnknownFormat(fmt) => write!(f, "Unknown format: {fmt}"),
            Self::Parse { line, message } => {
                write!(f, "Parse error on line {line}: {message}")
            }
            Self::InvalidKind(kind) => write!(f, "Invalid transaction kind: {kind}"),
            Self::InvalidHeader(found) => write!(f, "Invalid CSV header: '{found}'"),
        }
    }
}

impl error::Error for AppError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for AppError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}
