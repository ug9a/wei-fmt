use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WeifmtError {
    EmptyAmount,
    InvalidDigit { value: String },
    DecimalsOutOfRange { value: String, max: u32 },
    MissingValue { flag: &'static str },
    UnknownFlag { flag: String },
    UnexpectedArgument { value: String },
}

impl fmt::Display for WeifmtError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WeifmtError::EmptyAmount => write!(f, "wei amount is required"),
            WeifmtError::InvalidDigit { value } => {
                write!(f, "wei amount must contain only decimal digits: {value}")
            }
            WeifmtError::DecimalsOutOfRange { value, max } => {
                write!(f, "decimals must be an integer from 0 to {max}: {value}")
            }
            WeifmtError::MissingValue { flag } => write!(f, "missing value for {flag}"),
            WeifmtError::UnknownFlag { flag } => write!(f, "unknown flag: {flag}"),
            WeifmtError::UnexpectedArgument { value } => {
                write!(f, "unexpected extra argument: {value}")
            }
        }
    }
}

impl std::error::Error for WeifmtError {}

#[cfg(test)]
mod tests {
    use super::WeifmtError;

    #[test]
    fn formats_display_messages() {
        let err = WeifmtError::DecimalsOutOfRange {
            value: "37".to_string(),
            max: 36,
        };
        assert_eq!(
            err.to_string(),
            "decimals must be an integer from 0 to 36: 37"
        );
    }
}
