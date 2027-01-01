/// Parses a human readable size such as `"256m"` or `"1g"` into bytes.
///
/// Units `b`, `k`, `m` and `g` are powers of 1024 and case-insensitive, with
/// an optional trailing `b` (`"kb"`, `"mb"`, `"gb"`). A bare number is bytes.
pub fn parse_size(input: &str) -> Result<i64, String> {
    let input = input.trim();
    let split = input
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(input.len());
    let (number, unit) = input.split_at(split);
    if number.is_empty() {
        return Err(format!("invalid size {input:?}: missing number"));
    }
    let multiplier: i64 = match unit.to_ascii_lowercase().as_str() {
        "" | "b" => 1,
        "k" | "kb" | "kib" => 1024,
        "m" | "mb" | "mib" => 1024 * 1024,
        "g" | "gb" | "gib" => 1024 * 1024 * 1024,
        _ => return Err(format!("invalid size {input:?}: unknown unit {unit:?}")),
    };
    let value: i64 = number
        .parse()
        .map_err(|_| format!("invalid size {input:?}"))?;
    value
        .checked_mul(multiplier)
        .filter(|bytes| *bytes > 0)
        .ok_or_else(|| format!("size out of range {input:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_units() {
        assert_eq!(parse_size("1024").unwrap(), 1024);
        assert_eq!(parse_size("64b").unwrap(), 64);
        assert_eq!(parse_size("1k").unwrap(), 1024);
        assert_eq!(parse_size("256m").unwrap(), 256 * 1024 * 1024);
        assert_eq!(parse_size("2G").unwrap(), 2 * 1024 * 1024 * 1024);
        assert_eq!(parse_size("10MB").unwrap(), 10 * 1024 * 1024);
        assert_eq!(parse_size(" 8mib ").unwrap(), 8 * 1024 * 1024);
    }

    #[test]
    fn rejects_invalid() {
        assert!(parse_size("").is_err());
        assert!(parse_size("m").is_err());
        assert!(parse_size("0").is_err());
        assert!(parse_size("10x").is_err());
        assert!(parse_size("-1m").is_err());
        assert!(parse_size("1.5g").is_err());
        assert!(parse_size("99999999999999999999g").is_err());
    }
}
