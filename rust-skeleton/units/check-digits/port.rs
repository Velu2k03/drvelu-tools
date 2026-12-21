//! Rust port of check-digits. Pure, no unsafe, bounded arithmetic.
#![forbid(unsafe_code)]
pub fn alphanumeric_value(char: String) -> Result<f64, String> {
    Ok(match char.chars().next() {
        Some(c @ '0'..='9') => f64::from(c as u32 - 48),
        Some(c @ 'A'..='Z') => f64::from(c as u32 - 55),
        _ => -1.0,
    })
}
pub fn mod97(text: String) -> Result<f64, String> {
    if text.is_empty() {
        return Ok(-1.0);
    }
    let mut rem = 0u32;
    for c in text.chars() {
        let v = match c {
            '0'..='9' => c as u32 - 48,
            'A'..='Z' => c as u32 - 55,
            _ => return Ok(-1.0),
        };
        rem = if v < 10 {
            (rem * 10 + v) % 97
        } else {
            (rem * 100 + v) % 97
        };
    }
    Ok(f64::from(rem))
}
pub fn mod97_check_digits(text: String) -> Result<f64, String> {
    let r = mod97(format!("{text}00"))?;
    Ok(if r < 0.0 { -1.0 } else { 98.0 - r })
}
fn digits(text: &str) -> Option<Vec<u32>> {
    if text.is_empty() {
        return None;
    }
    text.chars()
        .map(|c| c.to_digit(10).filter(|_| c.is_ascii_digit()))
        .collect()
}
pub fn mod11_10_check_digit(body: String) -> Result<f64, String> {
    let Some(ds) = digits(&body) else {
        return Ok(-1.0);
    };
    let mut product = 10u32;
    for d in ds {
        let mut sum = (d + product) % 10;
        if sum == 0 {
            sum = 10;
        }
        product = (2 * sum) % 11;
    }
    Ok(f64::from((11 - product) % 10))
}
pub fn mod11_10_valid(text: String) -> Result<bool, String> {
    if text.encode_utf16().count() < 2 {
        return Ok(false);
    }
    let Some(last) = text.chars().last().filter(|c| c.is_ascii_digit()) else {
        return Ok(false);
    };
    let body = &text[..text.len() - last.len_utf8()];
    let check = mod11_10_check_digit(body.to_string())?;
    Ok(check >= 0.0 && check == f64::from(last as u32 - 48))
}
pub fn luhn_valid(text: String) -> Result<bool, String> {
    let Some(ds) = digits(&text) else {
        return Ok(false);
    };
    if ds.len() < 2 {
        return Ok(false);
    }
    let mut sum = 0u32;
    for (i, d) in ds.iter().rev().enumerate() {
        let mut digit = *d;
        if i % 2 == 1 {
            digit *= 2;
            if digit > 9 {
                digit -= 9;
            }
        }
        sum = (sum + digit) % 10;
    }
    Ok(sum.is_multiple_of(10))
}
pub fn weighted_sum(text: String, weights: Vec<f64>) -> Result<f64, String> {
    let Some(ds) = digits(&text) else {
        return Ok(-1.0);
    };
    if ds.len() < weights.len() {
        return Ok(-1.0);
    }
    Ok(weights
        .iter()
        .enumerate()
        .map(|(i, w)| f64::from(ds[i]) * w)
        .sum())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known() {
        assert_eq!(mod97("WEST12345698765432GB82".into()).unwrap(), 1.0);
        assert_eq!(
            mod97_check_digits("370400440532013000DE".into()).unwrap(),
            89.0
        );
        assert!(mod11_10_valid("136695976".into()).unwrap());
        assert!(luhn_valid("4111111111111111".into()).unwrap());
        assert_eq!(
            weighted_sum("123".into(), vec![3.0, 2.0, 1.0]).unwrap(),
            10.0
        );
        assert_eq!(alphanumeric_value("É".into()).unwrap(), -1.0);
    }
}
