//! The Rust port of `src/engines/byte-order-mark/`.

#![forbid(unsafe_code)]

use crate::js;
use serde_json::{Value, json};

/// Checked in priority order: UTF-32LE before UTF-16LE since its prefix overlaps.
const ORDER: &[(&str, &[u8])] = &[
    ("utf-32le", &[0xff, 0xfe, 0x00, 0x00]),
    ("utf-32be", &[0x00, 0x00, 0xfe, 0xff]),
    ("utf-8", &[0xef, 0xbb, 0xbf]),
    ("utf-16le", &[0xff, 0xfe]),
    ("utf-16be", &[0xfe, 0xff]),
];

fn js_to_int32(x: f64) -> i32 {
    if !x.is_finite() || x == 0.0 {
        return 0;
    }
    let bits = x.to_bits();
    let exp = ((bits >> 52) & 0x7ff) as i32 - 1023;
    if exp < 0 {
        return 0;
    }
    let mant = (1u64 << 52) | (bits & ((1u64 << 52) - 1));
    let shift = exp - 52;
    let mag = match shift {
        0..=31 => (mant as u32).wrapping_shl(shift as u32),
        -63..=-1 => (mant >> ((-shift) as u32)) as u32,
        _ => 0u32,
    };
    if (bits >> 63) != 0 {
        mag.wrapping_neg() as i32
    } else {
        mag as i32
    }
}

fn js_to_number(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => f64::from(*b),
        Value::String(s) if s.trim().is_empty() => 0.0,
        Value::String(s) => s.trim().parse().unwrap_or(f64::NAN),
        Value::Array(a) => match a.as_slice() {
            [] => 0.0,
            [x] => js_to_number(x),
            _ => f64::NAN,
        },
        _ => js::as_number(v).unwrap_or(f64::NAN),
    }
}

fn bytes_marker(v: &Value) -> Option<&[Value]> {
    v.as_object()
        .filter(|o| o.len() == 1)?
        .get("$bytes")?
        .as_array()
        .map(Vec::as_slice)
}

fn value_to_u8(item: &Value) -> u8 {
    item.as_u64().map_or_else(
        || (js_to_int32(js_to_number(item)) & 0xff) as u8,
        |n| (n & 0xff) as u8,
    )
}

fn err_len(bytes: &Value) -> String {
    let who = if bytes.is_null() { "null" } else { "undefined" };
    format!("TypeError: Cannot read properties of {who} (reading 'length')")
}

fn match_bom(bytes: &Value) -> Result<Option<(&'static str, usize)>, String> {
    if bytes.is_null() || js::is_undefined(bytes) {
        return Err(err_len(bytes));
    }
    let Some(arr) = bytes_marker(bytes).or_else(|| bytes.as_array().map(Vec::as_slice)) else {
        return Ok(None);
    };
    Ok(ORDER
        .iter()
        .find(|(_, mark)| {
            arr.len() >= mark.len()
                && mark.iter().enumerate().all(|(i, &b)| {
                    arr[i].as_u64() == Some(u64::from(b)) || arr[i].as_f64() == Some(f64::from(b))
                })
        })
        .map(|&(enc, mark)| (enc, mark.len())))
}

/// Port of `detectBom` (`src/engines/byte-order-mark/index.ts:44`).
pub fn detect_bom(bytes: Value) -> Result<Option<Value>, String> {
    Ok(match_bom(&bytes)?
        .map(|(encoding, length)| json!({ "encoding": encoding, "length": length })))
}

/// Port of `stripBom` (`src/engines/byte-order-mark/index.ts:53`).
pub fn strip_bom(bytes: Value) -> Result<Value, String> {
    let Some((_, len)) = match_bom(&bytes)? else {
        return Ok(bytes);
    };
    if let Some(arr) = bytes_marker(&bytes) {
        return Ok(json!({ "$bytes": arr[len..].to_vec() }));
    }
    if let Value::Array(arr) = &bytes {
        return Ok(Value::Array(arr[len..].to_vec()));
    }
    Ok(bytes)
}

/// Port of `prependBom` (`src/engines/byte-order-mark/index.ts:59`).
pub fn prepend_bom(bytes: Value, encoding: String) -> Result<Value, String> {
    let Some(&(_, mark)) = ORDER.iter().find(|&&(enc, _)| enc == encoding) else {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'length')".to_string(),
        );
    };
    if bytes.is_null() || js::is_undefined(&bytes) {
        return Err(err_len(&bytes));
    }
    let body: Vec<u8> =
        if let Some(arr) = bytes_marker(&bytes).or_else(|| bytes.as_array().map(Vec::as_slice)) {
            arr.iter().map(value_to_u8).collect()
        } else if let Value::String(s) = &bytes {
            s.encode_utf16()
                .map(|u| {
                    char::from_u32(u32::from(u))
                        .and_then(|c| c.to_digit(10))
                        .map_or(0, |d| d as u8)
                })
                .collect()
        } else {
            return Err("RangeError: offset is out of bounds".to_string());
        };
    let mut out = Vec::new();
    let total = mark
        .len()
        .checked_add(body.len())
        .ok_or("RangeError: Invalid typed array length")?;
    out.try_reserve_exact(total)
        .map_err(|_| "RangeError: Invalid typed array length".to_string())?;
    out.extend(mark.iter().chain(&body).map(|&b| Value::from(b)));
    Ok(json!({ "$bytes": out }))
}

/// Port of `isUtf8` (`src/engines/byte-order-mark/index.ts:68`).
pub fn is_utf8(bytes: Value) -> Result<bool, String> {
    let Some(arr) = bytes_marker(&bytes) else {
        return Ok(false);
    };
    let buf: Vec<u8> = arr.iter().map(value_to_u8).collect();
    Ok(std::str::from_utf8(&buf).is_ok())
}
