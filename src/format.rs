use crate::error::WeifmtError;

pub const DEFAULT_DECIMALS: u32 = 18;
pub const MAX_DECIMALS: u32 = 36;

pub fn format_wei(input: &str, decimals: u32) -> Result<String, WeifmtError> {
    if input.is_empty() {
        return Err(WeifmtError::EmptyAmount);
    }
    if decimals > MAX_DECIMALS {
        return Err(WeifmtError::DecimalsOutOfRange {
            value: decimals.to_string(),
            max: MAX_DECIMALS,
        });
    }
    if !input.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(WeifmtError::InvalidDigit {
            value: input.to_string(),
        });
    }
    let digits = input.trim_start_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    if decimals == 0 {
        return Ok(digits.to_string());
    }
    let scale = decimals as usize;
    if digits.len() <= scale {
        let mut fraction = String::with_capacity(scale);
        for _ in 0..(scale - digits.len()) {
            fraction.push('0');
        }
        fraction.push_str(digits);
        Ok(join_parts("0", &fraction))
    } else {
        let split = digits.len() - scale;
        Ok(join_parts(&digits[..split], &digits[split..]))
    }
}

fn join_parts(integer: &str, fraction: &str) -> String {
    let trimmed = fraction.trim_end_matches('0');
    if trimmed.is_empty() {
        integer.to_string()
    } else {
        format!("{integer}.{trimmed}")
    }
}

#[cfg(test)]
mod tests {
    use super::{format_wei, MAX_DECIMALS};
    use crate::error::WeifmtError;

    #[test]
    fn formats_one_ether() {
        assert_eq!(format_wei("1000000000000000000", 18).unwrap(), "1");
    }

    #[test]
    fn keeps_fractional_ether() {
        assert_eq!(format_wei("1234500000000000000", 18).unwrap(), "1.2345");
    }

    #[test]
    fn trims_leading_and_trailing_zeroes() {
        assert_eq!(format_wei("0000000000000000001", 18).unwrap(), "0.000000000000000001");
        assert_eq!(format_wei("1500000000000000000", 18).unwrap(), "1.5");
    }

    #[test]
    fn supports_other_decimal_places() {
        assert_eq!(format_wei("1234", 2).unwrap(), "12.34");
        assert_eq!(format_wei("1234", 0).unwrap(), "1234");
    }

    #[test]
    fn rejects_non_digits() {
        let err = format_wei("12x", 18).unwrap_err();
        assert_eq!(
            err,
            WeifmtError::InvalidDigit {
                value: "12x".to_string()
            }
        );
    }

    #[test]
    fn rejects_excess_decimals() {
        let err = format_wei("1", MAX_DECIMALS + 1).unwrap_err();
        assert!(matches!(err, WeifmtError::DecimalsOutOfRange { .. }));
    }
}
