use anyhow::{Result, bail};

pub fn parse_size(input: &str) -> Result<u64> {
    let value = input.trim();
    if value.is_empty() {
        bail!("size is empty");
    }

    let split_at = value
        .find(|ch: char| !ch.is_ascii_digit() && ch != '.')
        .unwrap_or(value.len());
    let (number_part, unit_part) = value.split_at(split_at);
    let number: f64 = number_part.parse()?;
    let multiplier = match unit_part.trim().to_ascii_lowercase().as_str() {
        "" | "b" => 1_f64,
        "k" | "kb" | "kib" => 1024_f64,
        "m" | "mb" | "mib" => 1024_f64.powi(2),
        "g" | "gb" | "gib" => 1024_f64.powi(3),
        "t" | "tb" | "tib" => 1024_f64.powi(4),
        other => bail!("unsupported size suffix: {other}"),
    };

    Ok((number * multiplier) as u64)
}

#[cfg(test)]
mod tests {
    use super::parse_size;

    #[test]
    fn parses_units() {
        assert_eq!(parse_size("10").unwrap(), 10);
        assert_eq!(parse_size("1k").unwrap(), 1024);
        assert_eq!(parse_size("1.5mb").unwrap(), 1572864);
    }
}
