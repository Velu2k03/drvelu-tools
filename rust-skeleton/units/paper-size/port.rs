//! The Rust port of `src/engines/paper-size/`.

#![forbid(unsafe_code)]

use crate::js;
use serde_json::{Value, json};

const POINTS_PER_INCH: f64 = 72.0;
const MM_PER_INCH: f64 = 25.4;
const MATCH_TOLERANCE_MM: f64 = 2.0;

const fn inch(value: f64) -> f64 {
    value * MM_PER_INCH
}

/// Every size this engine knows, most common families first.
const PAPER_SIZES: &[(&str, &str, &str, f64, f64)] = &[
    ("a0", "A0", "iso-a", 841.0, 1189.0),
    ("a1", "A1", "iso-a", 594.0, 841.0),
    ("a2", "A2", "iso-a", 420.0, 594.0),
    ("a3", "A3", "iso-a", 297.0, 420.0),
    ("a4", "A4", "iso-a", 210.0, 297.0),
    ("a5", "A5", "iso-a", 148.0, 210.0),
    ("a6", "A6", "iso-a", 105.0, 148.0),
    ("a7", "A7", "iso-a", 74.0, 105.0),
    ("a8", "A8", "iso-a", 52.0, 74.0),
    ("a9", "A9", "iso-a", 37.0, 52.0),
    ("a10", "A10", "iso-a", 26.0, 37.0),
    ("letter", "Letter", "us", inch(8.5), inch(11.0)),
    ("legal", "Legal", "us", inch(8.5), inch(14.0)),
    ("tabloid", "Tabloid", "us", inch(11.0), inch(17.0)),
    ("executive", "Executive", "us", inch(7.25), inch(10.5)),
    ("half-letter", "Half Letter", "us", inch(5.5), inch(8.5)),
    ("ansi-c", "ANSI C", "us", inch(17.0), inch(22.0)),
    ("ansi-d", "ANSI D", "us", inch(22.0), inch(34.0)),
    ("ansi-e", "ANSI E", "us", inch(34.0), inch(44.0)),
    ("b0", "B0", "iso-b", 1000.0, 1414.0),
    ("b1", "B1", "iso-b", 707.0, 1000.0),
    ("b2", "B2", "iso-b", 500.0, 707.0),
    ("b3", "B3", "iso-b", 353.0, 500.0),
    ("b4", "B4", "iso-b", 250.0, 353.0),
    ("b5", "B5", "iso-b", 176.0, 250.0),
    ("b6", "B6", "iso-b", 125.0, 176.0),
    ("b7", "B7", "iso-b", 88.0, 125.0),
    ("b8", "B8", "iso-b", 62.0, 88.0),
    ("b9", "B9", "iso-b", 44.0, 62.0),
    ("b10", "B10", "iso-b", 31.0, 44.0),
    ("c0", "C0", "iso-c", 917.0, 1297.0),
    ("c1", "C1", "iso-c", 648.0, 917.0),
    ("c2", "C2", "iso-c", 458.0, 648.0),
    ("c3", "C3", "iso-c", 324.0, 458.0),
    ("c4", "C4", "iso-c", 229.0, 324.0),
    ("c5", "C5", "iso-c", 162.0, 229.0),
    ("c6", "C6", "iso-c", 114.0, 162.0),
    ("c7", "C7", "iso-c", 81.0, 114.0),
    ("c8", "C8", "iso-c", 57.0, 81.0),
    ("c9", "C9", "iso-c", 40.0, 57.0),
    ("c10", "C10", "iso-c", 28.0, 40.0),
    ("dl", "DL", "envelope", 110.0, 220.0),
    ("jis-b4", "JIS B4", "jis-b", 257.0, 364.0),
    ("jis-b5", "JIS B5", "jis-b", 182.0, 257.0),
    ("jis-b6", "JIS B6", "jis-b", 128.0, 182.0),
    ("slide-16-9", "16:9", "slide", inch(7.5), inch(40.0 / 3.0)),
    ("slide-4-3", "4:3", "slide", inch(7.5), inch(10.0)),
];

/// JS `Math.round`: rounds half towards `+Infinity`, returning `-0` for `[-0.5, -0)`.
fn js_math_round(x: f64) -> f64 {
    if !x.is_finite() || x == 0.0 || x.fract() == 0.0 {
        return x;
    }
    if (-0.5..0.0).contains(&x) {
        return -0.0;
    }
    let f = x.floor();
    if x - f >= 0.5 { f + 1.0 } else { f }
}

/// Port of `pointsToMm` (`src/engines/paper-size/index.ts:77`).
pub fn points_to_mm(points: f64) -> Result<f64, String> {
    Ok((points / POINTS_PER_INCH) * MM_PER_INCH)
}

/// Port of `pointsToInches` (`src/engines/paper-size/index.ts:81`).
pub fn points_to_inches(points: f64) -> Result<f64, String> {
    Ok(points / POINTS_PER_INCH)
}

/// Port of `orientationOf` (`src/engines/paper-size/index.ts:88`).
pub fn orientation_of(width: f64, height: f64) -> Result<String, String> {
    let (w, h) = (width.abs(), height.abs());
    let s = if (w - h).abs() < 0.5 {
        "square"
    } else if h > w {
        "portrait"
    } else {
        "landscape"
    };
    Ok(s.to_string())
}

/// Port of `matchPaper` (`src/engines/paper-size/index.ts:109`).
pub fn match_paper(width: f64, height: f64) -> Result<Value, String> {
    let a = (width.abs() / POINTS_PER_INCH) * MM_PER_INCH;
    let b = (height.abs() / POINTS_PER_INCH) * MM_PER_INCH;
    if !a.is_finite() || !b.is_finite() || a <= 0.0 || b <= 0.0 {
        return Ok(json!({ "size": null, "exact": false, "offByMm": js::number(f64::INFINITY) }));
    }
    let (short_side, long_side) = (a.min(b), a.max(b));
    let mut best: Option<&(&str, &str, &str, f64, f64)> = None;
    let mut best_off = f64::INFINITY;
    for entry in PAPER_SIZES {
        let off = (entry.3 - short_side)
            .abs()
            .max((entry.4 - long_side).abs());
        if off < best_off {
            best = Some(entry);
            best_off = off;
        }
    }
    let size = best.map(|&(id, name, family, short_mm, long_mm)| {
        json!({ "id": id, "name": name, "family": family, "shortMm": js::number(short_mm), "longMm": js::number(long_mm) })
    });
    Ok(
        json!({ "size": size, "exact": best_off <= MATCH_TOLERANCE_MM, "offByMm": js::number(best_off) }),
    )
}

/// Port of `roundTo` (`src/engines/paper-size/index.ts:131`).
pub fn round_to(value: f64, decimals: f64) -> Result<f64, String> {
    let factor = 10.0_f64.powf(decimals);
    let rounded = js_math_round(value * factor) / factor;
    Ok(if rounded == 0.0 && rounded.is_sign_negative() {
        0.0
    } else {
        rounded
    })
}
