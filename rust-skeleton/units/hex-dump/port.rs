//! The Rust port of `src/engines/hex-dump/`.

#![forbid(unsafe_code)]

use crate::js;
use serde_json::Value;
use std::fmt::Write;

const MAX_STR: usize = 536_870_888;
const RANGE_ERR: &str = "RangeError: Invalid string length";

fn to_i32(x: f64) -> i32 {
    if !x.is_finite() || x == 0.0 {
        return 0;
    }
    let b = x.to_bits();
    let s = ((b >> 52) & 0x7ff) as i32 - 1075;
    let m = (1u64 << 52) | (b & ((1u64 << 52) - 1));
    let v = match s {
        0..=31 => (m as u32).wrapping_shl(s as u32),
        -63..=-1 => (m >> (-s)) as u32,
        _ => 0,
    };
    if (b >> 63) != 0 {
        v.wrapping_neg() as i32
    } else {
        v as i32
    }
}

fn as_u8(v: &Value) -> u8 {
    v.as_u64()
        .map_or_else(|| to_i32(to_num(v)) as u8, |n| n as u8)
}

fn to_num(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => f64::from(*b),
        Value::String(s) if s.trim().is_empty() => 0.0,
        Value::String(s) => s.trim().parse().unwrap_or(f64::NAN),
        Value::Array(a) if a.len() == 1 => to_num(&a[0]),
        Value::Array(a) if a.is_empty() => 0.0,
        _ => js::as_number(v).unwrap_or(f64::NAN),
    }
}

fn read_bytes(v: &Value, dump: bool) -> Result<Vec<u8>, String> {
    if v.is_null() || js::is_undefined(v) {
        let who = if v.is_null() { "null" } else { "undefined" };
        return Err(format!(
            "TypeError: Cannot read properties of {who} (reading 'length')"
        ));
    }
    if let Some(a) = v
        .as_object()
        .filter(|o| o.len() == 1)
        .and_then(|o| o.get("$bytes")?.as_array())
    {
        return Ok(a.iter().map(as_u8).collect());
    }
    match v {
        Value::Array(a) if dump && !a.is_empty() => {
            Err("TypeError: bytes.subarray is not a function".into())
        }
        Value::String(s) if dump && !s.is_empty() => {
            Err("TypeError: bytes.subarray is not a function".into())
        }
        Value::Array(a) => Ok(a.iter().map(as_u8).collect()),
        Value::String(s) if !dump => Ok(s
            .encode_utf16()
            .map(|u| {
                char::from_u32(u.into())
                    .and_then(|c| c.to_digit(10))
                    .unwrap_or(0) as u8
            })
            .collect()),
        _ => Ok(Vec::new()),
    }
}

fn parse_opts(opts: &Value) -> Result<(usize, f64, f64), String> {
    if opts.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'width')".into());
    }
    let Some(o) = opts.as_object().filter(|_| !js::is_undefined(opts)) else {
        return Ok((16, 0.0, 8.0));
    };
    let get = |k| {
        o.get(k)
            .filter(|v| !v.is_null() && !js::is_undefined(v))
            .map(to_num)
    };
    let wf = get("width").unwrap_or(16.0).floor();
    let w = if wf.is_finite() {
        wf.clamp(1.0, 64.0) as usize
    } else {
        16
    };
    Ok((
        w,
        get("offset").unwrap_or(0.0),
        get("offsetDigits").unwrap_or(8.0),
    ))
}

fn fmt_row(slice: &[u8], w: usize, pad: usize) -> (String, String) {
    let mut hex = String::with_capacity(pad.max(slice.len() * 3));
    let mut asc = String::with_capacity(slice.len());
    for (i, &b) in slice.iter().enumerate() {
        if i > 0 {
            hex.push(' ');
        }
        if i == 8 && w > 8 {
            hex.push(' ');
        }
        let _ = write!(hex, "{b:02x}");
        asc.push(if (0x20..=0x7e).contains(&b) {
            b as char
        } else {
            '.'
        });
    }
    if hex.len() < pad {
        hex.extend(std::iter::repeat_n(' ', pad - hex.len()));
    }
    (hex, asc)
}

/// Port of `byteHex` (`src/engines/hex-dump/index.ts:26`).
pub fn byte_hex(byte: f64) -> Result<String, String> {
    Ok(format!("{:02x}", to_i32(byte) as u8))
}

/// Port of `toHex` (`src/engines/hex-dump/index.ts:31`).
pub fn to_hex(bytes: Value, separator: Option<String>) -> Result<String, String> {
    let items = read_bytes(&bytes, false)?;
    let sep = separator.as_deref().unwrap_or(" ");
    let cap =
        items.len().saturating_mul(2) + items.len().saturating_sub(1).saturating_mul(sep.len());
    let mut out = String::new();
    out.try_reserve_exact(cap)
        .map_err(|_| RANGE_ERR.to_string())?;
    for (i, &b) in items.iter().enumerate() {
        if i > 0 {
            out.push_str(sep);
        }
        let _ = write!(out, "{b:02x}");
    }
    Ok(out)
}

/// Port of `printable` (`src/engines/hex-dump/index.ts:38`).
pub fn printable(byte: f64) -> Result<String, String> {
    let c = (32.0..=126.0)
        .contains(&byte)
        .then(|| char::from_u32(u32::from(to_i32(byte) as u16)))
        .flatten();
    Ok(c.unwrap_or('.').to_string())
}

/// Port of `formatOffset` (`src/engines/hex-dump/index.ts:43`).
pub fn format_offset(offset: f64, digits: Option<f64>) -> Result<String, String> {
    let b = offset.floor().to_bits();
    let (sh, sig) = (
        ((b >> 52) & 0x7ff) as i32 - 1075,
        (1u64 << 52) | (b & ((1u64 << 52) - 1)),
    );
    let hex = if offset.is_nan() {
        "NAN".into()
    } else if offset.is_infinite() && offset > 0.0 {
        "INFINITY".into()
    } else if offset.floor() <= 0.0 {
        "0".into()
    } else if sh <= 0 {
        format!("{:X}", if -sh >= 64 { 0 } else { sig >> (-sh) })
    } else {
        format!(
            "{:X}{}",
            u128::from(sig) << (sh as usize % 4),
            "0".repeat(sh as usize / 4)
        )
    };
    let d = digits.unwrap_or(8.0);
    let tf = if d.is_nan() || d <= 0.0 {
        0.0
    } else {
        d.floor()
    };
    if (d.is_infinite() && d > 0.0) || tf > MAX_STR as f64 {
        return Err(RANGE_ERR.into());
    }
    let t = tf as usize;
    if t <= hex.len() {
        return Ok(hex);
    }
    let mut buf = Vec::new();
    buf.try_reserve_exact(t)
        .map_err(|_| RANGE_ERR.to_string())?;
    buf.resize(t - hex.len(), b'0');
    buf.extend_from_slice(hex.as_bytes());
    String::from_utf8(buf).map_err(|_| RANGE_ERR.into())
}

/// Port of `dumpRows` (`src/engines/hex-dump/index.ts:53`).
pub fn dump_rows(bytes: Value, options: Value) -> Result<Vec<Value>, String> {
    let (w, base, _) = parse_opts(&options)?;
    Ok(read_bytes(&bytes, true)?
        .chunks(w)
        .enumerate()
        .map(|(i, s)| {
            let (hex, ascii) = fmt_row(s, w, 0);
            serde_json::json!({ "offset": js::number(base + (i * w) as f64), "hex": hex, "ascii": ascii })
        })
        .collect())
}

/// Port of `formatDump` (`src/engines/hex-dump/index.ts:75`).
pub fn format_dump(bytes: Value, options: Value) -> Result<String, String> {
    let (w, base, digits) = parse_opts(&options)?;
    let (data, pad) = (read_bytes(&bytes, true)?, w * 3 - 1 + usize::from(w > 8));
    let mut lines = Vec::with_capacity(data.len().div_ceil(w));
    for (i, s) in data.chunks(w).enumerate() {
        let (hex, asc) = fmt_row(s, w, pad);
        let off = format_offset(base + (i * w) as f64, Some(digits))?;
        let mut line = String::new();
        line.try_reserve_exact(off.len() + hex.len() + asc.len() + 6)
            .map_err(|_| RANGE_ERR.to_string())?;
        line.extend([off.as_str(), "  ", hex.as_str(), "  |", asc.as_str(), "|"]);
        lines.push(line);
    }
    Ok(lines.join("\n"))
}
