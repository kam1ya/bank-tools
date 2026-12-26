use crate::AppError;
use std::fmt;
use std::str::FromStr;

/// Represents the direction of a financial transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionKind {
    /// Incoming funds.
    Income,
    /// Outgoing funds.
    Expense,
}

impl fmt::Display for TransactionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Income => "income",
            Self::Expense => "expense",
        };
        write!(f, "{}", s)
    }
}

impl FromStr for TransactionKind {
    type Err = AppError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "income" => Ok(Self::Income),
            "expense" => Ok(Self::Expense),
            other => Err(AppError::InvalidKind(other.to_owned())),
        }
    }
}

/// Represents a single financial transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    /// Transaction date in `YYYY-MM-DD` format.
    pub date: String,
    /// Transaction category name.
    pub category: String,
    /// Direction of the transaction (`Income` or `Expense`).
    pub kind: TransactionKind,
    /// Monetary amount in minor units (e.g. cents) or whole units.
    pub amount: i64,
}

impl Transaction {
    /// Creates a new transaction from field values.
    #[must_use]
    pub fn new(
        date: impl Into<String>,
        category: impl Into<String>,
        kind: TransactionKind,
        amount: i64,
    ) -> Self {
        Self {
            date: date.into(),
            category: category.into(),
            kind,
            amount,
        }
    }
}

impl fmt::Display for Transaction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Transaction {{ date: {}, category: {}, kind: {}, amount: {} }}",
            self.date, self.category, self.kind, self.amount
        )
    }
}