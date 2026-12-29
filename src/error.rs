use std::{error, fmt, io, string};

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
    /// Invalid magic bytes in binary format header.
    InvalidMagic([u8; 4]),
    /// An invalid byte value was encountered for a transaction kind in binary format.
    InvalidKindByte(u8),
    /// Invalid UTF-8 bytes encountered while decoding a binary string field.
    InvalidUtf8 {
        /// Name of the field being decoded.
        field: &'static str,
        /// Underlying UTF-8 decoding error.
        source: string::FromUtf8Error,
    },
    /// Extra unexpected bytes remained after reading all declared binary records.
    TrailingBytes,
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
            Self::InvalidMagic(found) => write!(f, "Invalid binary magic bytes: {found:?}"),
            Self::InvalidKindByte(byte) => write!(f, "Invalid transaction kind byte: {byte}"),
            Self::InvalidUtf8 { field, source } => {
                write!(f, "Invalid UTF-8 in '{field}': {source}")
            }
            Self::TrailingBytes => write!(f, "Unexpected trailing bytes at end of binary stream"),
        }
    }
}

impl error::Error for AppError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::InvalidUtf8 { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl From<io::Error> for AppError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}
