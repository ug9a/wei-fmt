use crate::error::WeifmtError;
use crate::format::{DEFAULT_DECIMALS, MAX_DECIMALS};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cli {
    pub amount: String,
    pub decimals: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Format(Cli),
    Help,
}

pub fn parse_args<I, S>(args: I) -> Result<Command, WeifmtError>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let mut amount = None;
    let mut decimals = DEFAULT_DECIMALS;
    let mut iter = args.into_iter().map(Into::into);

    while let Some(arg) = iter.next() {
        if arg == "-h" || arg == "--help" {
            return Ok(Command::Help);
        }
        if arg == "--decimals" {
            let value = iter
                .next()
                .ok_or(WeifmtError::MissingValue { flag: "--decimals" })?;
            decimals = parse_decimals(value)?;
            continue;
        }
        if let Some(value) = arg.strip_prefix("--decimals=") {
            decimals = parse_decimals(value.to_string())?;
            continue;
        }
        if arg.starts_with('-') {
            return Err(WeifmtError::UnknownFlag { flag: arg });
        }
        if amount.is_some() {
            return Err(WeifmtError::UnexpectedArgument { value: arg });
        }
        amount = Some(arg);
    }

    let amount = amount.ok_or(WeifmtError::EmptyAmount)?;
    Ok(Command::Format(Cli { amount, decimals }))
}

fn parse_decimals(value: String) -> Result<u32, WeifmtError> {
    let parsed = value.parse::<u32>().map_err(|_| WeifmtError::DecimalsOutOfRange {
        value: value.clone(),
        max: MAX_DECIMALS,
    })?;
    if parsed > MAX_DECIMALS {
        return Err(WeifmtError::DecimalsOutOfRange {
            value: parsed.to_string(),
            max: MAX_DECIMALS,
        });
    }
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::{parse_args, Cli, Command};

    #[test]
    fn parses_amount_and_default_decimals() {
        let command = parse_args(["1234500000000000000"]).unwrap();
        assert_eq!(
            command,
            Command::Format(Cli {
                amount: "1234500000000000000".to_string(),
                decimals: 18,
            })
        );
    }

    #[test]
    fn parses_separate_decimals_flag() {
        let command = parse_args(["1234", "--decimals", "2"]).unwrap();
        assert_eq!(
            command,
            Command::Format(Cli {
                amount: "1234".to_string(),
                decimals: 2,
            })
        );
    }

    #[test]
    fn parses_equals_decimals_flag() {
        let command = parse_args(["1234", "--decimals=0"]).unwrap();
        assert_eq!(
            command,
            Command::Format(Cli {
                amount: "1234".to_string(),
                decimals: 0,
            })
        );
    }

    #[test]
    fn reports_help() {
        assert_eq!(parse_args(["--help"]).unwrap(), Command::Help);
    }
}
