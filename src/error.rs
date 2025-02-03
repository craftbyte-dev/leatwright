//! The one error type every calculation returns.

use thiserror::Error;

/// Everything that can go wrong between reading a mill description and printing an answer.
#[derive(Debug, Error, PartialEq)]
pub enum Error {
    /// A quantity, number or name that could not be read.
    #[error("cannot read {what} from {text:?}")]
    Parse { what: &'static str, text: String },

    /// A unit the quantity does not know.
    #[error("unknown unit {unit:?} for {what}")]
    Unit { what: &'static str, unit: String },

    /// A value outside the range a formula or a rule of the trade allows.
    #[error("{0}")]
    Range(String),

    /// An iteration that did not settle.
    #[error("{what} did not converge in {iterations} iterations")]
    NoConvergence {
        what: &'static str,
        iterations: usize,
    },

    /// A mill description that is inconsistent or incomplete.
    #[error("{0}")]
    Spec(String),

    /// A file that could not be read or written.
    #[error("{path}: {message}")]
    Io { path: String, message: String },
}

/// The result type used across the crate.
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    /// A range error built from anything printable.
    pub fn range(message: impl Into<String>) -> Self {
        Error::Range(message.into())
    }

    /// A specification error built from anything printable.
    pub fn spec(message: impl Into<String>) -> Self {
        Error::Spec(message.into())
    }

    /// An input or output error for one path.
    pub fn io(path: impl AsRef<std::path::Path>, err: impl std::fmt::Display) -> Self {
        Error::Io {
            path: path.as_ref().display().to_string(),
            message: err.to_string(),
        }
    }
}

/// Refuse a value that is not a finite number above zero.
pub fn positive(what: &str, value: f64) -> Result<f64> {
    if value.is_finite() && value > 0.0 {
        Ok(value)
    } else {
        Err(Error::range(format!(
            "{what} must be above zero, not {value}"
        )))
    }
}

/// Refuse a value that is negative or not finite; zero is allowed.
pub fn not_negative(what: &str, value: f64) -> Result<f64> {
    if value.is_finite() && value >= 0.0 {
        Ok(value)
    } else {
        Err(Error::range(format!(
            "{what} cannot be negative, not {value}"
        )))
    }
}

/// Refuse a fraction outside 0 to 1.
pub fn fraction(what: &str, value: f64) -> Result<f64> {
    if value.is_finite() && (0.0..=1.0).contains(&value) {
        Ok(value)
    } else {
        Err(Error::range(format!(
            "{what} must lie between 0 and 1, not {value}"
        )))
    }
}
