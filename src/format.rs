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
