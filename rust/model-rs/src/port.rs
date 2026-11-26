//! The Rust port of `model/ecg-core.mjs`: the ECG signal model.
//!
//! The model itself is pure arithmetic: the condition table, `buildMorph`, `genRhythm`, `vbeat`
//! and `sig`. The exported wrappers at the bottom of the source coerce their arguments the way
//! JavaScript does: `CONDS.find` compares with `===`, and `unknown condition: ` uses `+`, so a
//! condition id that is not a string never matches and is printed with `String(value)`. Those
//! arguments therefore arrive as [`Value`] and are coerced here; every result is typed.

#![forbid(unsafe_code)]

use std::f64::consts::PI;

use serde::Serialize;
use serde::ser::{SerializeMap, SerializeStruct};
use serde_json::Value;

/// Leads, in page order.
const LEADS: [&str; 12] = [
    "I", "II", "III", "aVR", "aVL", "aVF", "V1", "V2", "V3", "V4", "V5", "V6",
];

const LEAD_I: usize = 0;
const LEAD_II: usize = 1;
const LEAD_III: usize = 2;
const LEAD_AVR: usize = 3;
const LEAD_AVL: usize = 4;
const LEAD_AVF: usize = 5;
const LEAD_V1: usize = 6;
const LEAD_V2: usize = 7;
const LEAD_V3: usize = 8;
const LEAD_V4: usize = 9;
const LEAD_V5: usize = 10;
const LEAD_V6: usize = 11;

/// [p, q, r, s, t] in mV, per lead.
const BASE: [[f64; 5]; 12] = [
    [0.08, -0.04, 0.55, -0.08, 0.2],
    [0.15, -0.05, 1.0, -0.12, 0.3],
    [0.07, -0.05, 0.55, -0.15, 0.12],
    [-0.11, 0.0, 0.12, -0.7, -0.25],
    [0.02, -0.05, 0.3, -0.2, 0.06],
    [0.11, -0.05, 0.75, -0.12, 0.2],
    [0.06, 0.0, 0.22, -0.9, 0.1],
    [0.07, 0.0, 0.45, -1.2, 0.4],
    [0.07, 0.0, 0.75, -0.8, 0.45],
    [0.07, -0.03, 1.25, -0.45, 0.4],
    [0.07, -0.06, 1.15, -0.2, 0.32],
    [0.07, -0.06, 0.9, -0.1, 0.25],
];

const VS: [f64; 12] = [
    0.6, 1.0, 0.9, -0.9, -0.4, 1.0, -0.9, -0.8, -0.3, 0.5, 0.9, 1.0,
];

const AFS: [f64; 12] = [0.4, 1.0, 0.9, -0.6, 0.3, 0.9, 1.3, 1.0, 0.6, 0.4, 0.3, 0.3];

const FLS: [f64; 12] = [
    0.2, 1.0, 1.0, -0.5, -0.2, 1.0, -0.6, -0.3, 0.15, 0.15, 0.15, 0.15,
];

/// Seconds of rhythm the model generates.
const LOOP: f64 = 240.0;

// ------------------------------------------------------------------------------ JS numbers

/// A number as `JSON.stringify` prints it: an integral double without `.0` (`1`, not `1.0`), and
/// the markers JSON has no syntax for (`{"$num":"NaN"}`, `-0`), which `index.cjs` revives.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Num(f64);

impl Serialize for Num {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::js::number(self.0).serialize(serializer)
    }
}

impl Num {
    /// The number itself, for callers that use the model directly.
    pub fn value(self) -> f64 {
        self.0
    }
}

fn num(v: f64) -> Num {
    Num(v)
}

/// A JS array index: `ToInt32`, wrapping modulo 2^32 like `|0`.
fn to_int32(x: f64) -> i32 {
    if !x.is_finite() {
        return 0;
    }
    let t = x.trunc();
    let m = t.rem_euclid(4_294_967_296.0);
    (m as u32) as i32
}

/// JS `String.prototype.trim` whitespace.
fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'..='\u{000D}'
            | ' '
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    )
}

/// JS `ToNumber` for a string: trimmed, `""` is `0`, `Infinity` and the radix prefixes, else a
/// decimal literal; anything else is `NaN`.
fn string_to_number(s: &str) -> f64 {
    let t = s.trim_matches(is_js_space);
    if t.is_empty() {
        return 0.0;
    }
    if t == "Infinity" || t == "+Infinity" {
        return f64::INFINITY;
    }
    if t == "-Infinity" {
        return f64::NEG_INFINITY;
    }
    let (negative, body) = match t.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let radix = [
        ("0x", 16),
        ("0X", 16),
        ("0b", 2),
        ("0B", 2),
        ("0o", 8),
        ("0O", 8),
    ]
    .iter()
    .find_map(|(prefix, radix)| body.strip_prefix(prefix).map(|digits| (digits, *radix)));
    if let Some((digits, radix)) = radix {
        return match u64::from_str_radix(digits, radix) {
            Ok(n) => {
                let n = n as f64;
                if negative { -n } else { n }
            }
            Err(_) => f64::NAN,
        };
    }
    let decimal = body
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'));
    if !decimal {
        return f64::NAN;
    }
    match body.parse::<f64>() {
        Ok(x) if negative => -x,
        Ok(x) => x,
        Err(_) => f64::NAN,
    }
}

/// JS property keys and `+` coercion: `String(value)`.
fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(_) => crate::js::number_to_string(v.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|x| {
                if x.is_null() || crate::js::is_undefined(x) {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => {
            if crate::js::is_undefined(v) {
                "undefined".to_string()
            } else if let Some(n) = crate::js::as_number(v) {
                crate::js::number_to_string(n)
            } else if let Some(units) = crate::js::string_units(v) {
                String::from_utf16_lossy(&units)
            } else {
                "[object Object]".to_string()
            }
        }
    }
}

/// JS `ToNumber`.
fn js_to_number(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Value::Number(_) => v.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => string_to_number(s),
        Value::Array(_) => string_to_number(&js_to_string(v)),
        Value::Object(_) => {
            if crate::js::is_undefined(v) {
                f64::NAN
            } else if let Some(n) = crate::js::as_number(v) {
                n
            } else if let Some(units) = crate::js::string_units(v) {
                string_to_number(&String::from_utf16_lossy(&units))
            } else {
                f64::NAN
            }
        }
    }
}

/// JS truthiness of an optional number: `0`, `NaN` and a missing field are falsy.
fn truthy(x: Option<f64>) -> Option<f64> {
    match x {
        Some(v) if v != 0.0 && !v.is_nan() => Some(v),
        _ => None,
    }
}

/// `x || default`.
fn or_num(x: Option<f64>, default: f64) -> f64 {
    match truthy(x) {
        Some(v) => v,
        None => default,
    }
}

// ------------------------------------------------------------------------------ tables

const FIELD_RT: u8 = 0;
const FIELD_RW: u8 = 1;
const FIELD_R2: u8 = 2;
const FIELD_R2T: u8 = 3;
const FIELD_R2W: u8 = 4;
const FIELD_ST: u8 = 5;
const FIELD_SW: u8 = 6;
const FIELD_TW1: u8 = 7;
const FIELD_TW2: u8 = 8;
const FIELD_ST_SEG: u8 = 9;
const FIELD_DELTA: u8 = 10;
const FIELD_PRSEG: u8 = 11;
const FIELD_U: u8 = 12;
const OPTIONAL_FIELDS: usize = 13;

/// One lead's morphology: the `M` table of the source. `p..qrs` are always present; the rest
/// only when the condition's `mod` sets them, which the serializer mirrors. JavaScript appends a
/// new key where it is first assigned, so `order` keeps that insertion order: `diff` compares
/// object keys in order for TypeScript units.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lead {
    p: f64,
    q: f64,
    r: f64,
    s: f64,
    t: f64,
    qrs: f64,
    rt: Option<f64>,
    rw: Option<f64>,
    r2: Option<f64>,
    r2t: Option<f64>,
    r2w: Option<f64>,
    s_t: Option<f64>,
    sw: Option<f64>,
    tw1: Option<f64>,
    tw2: Option<f64>,
    st: Option<f64>,
    delta: Option<f64>,
    prseg: Option<f64>,
    u: Option<f64>,
    order: [u8; OPTIONAL_FIELDS],
    order_len: u8,
}

impl Lead {
    /// Records that `field` now exists, at the end of the key order unless already there.
    fn note(&mut self, field: u8) {
        let len = self.order_len as usize;
        if !self.order[..len].contains(&field) && len < OPTIONAL_FIELDS {
            self.order[len] = field;
            self.order_len = (len + 1) as u8;
        }
    }
}

impl Serialize for Lead {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut st = serializer.serialize_struct("Lead", 6 + self.order_len as usize)?;
        st.serialize_field("p", &num(self.p))?;
        st.serialize_field("q", &num(self.q))?;
        st.serialize_field("r", &num(self.r))?;
        st.serialize_field("s", &num(self.s))?;
        st.serialize_field("t", &num(self.t))?;
        st.serialize_field("qrs", &num(self.qrs))?;
        for at in 0..self.order_len as usize {
            match self.order[at] {
                FIELD_RT => st.serialize_field("rt", &num(self.rt.unwrap_or(0.0)))?,
                FIELD_RW => st.serialize_field("rw", &num(self.rw.unwrap_or(0.0)))?,
                FIELD_R2 => st.serialize_field("r2", &num(self.r2.unwrap_or(0.0)))?,
                FIELD_R2T => st.serialize_field("r2t", &num(self.r2t.unwrap_or(0.0)))?,
                FIELD_R2W => st.serialize_field("r2w", &num(self.r2w.unwrap_or(0.0)))?,
                FIELD_ST => st.serialize_field("sT", &num(self.s_t.unwrap_or(0.0)))?,
                FIELD_SW => st.serialize_field("sw", &num(self.sw.unwrap_or(0.0)))?,
                FIELD_TW1 => st.serialize_field("tw1", &num(self.tw1.unwrap_or(0.0)))?,
                FIELD_TW2 => st.serialize_field("tw2", &num(self.tw2.unwrap_or(0.0)))?,
                FIELD_ST_SEG => st.serialize_field("st", &num(self.st.unwrap_or(0.0)))?,
                FIELD_DELTA => st.serialize_field("delta", &num(self.delta.unwrap_or(0.0)))?,
                FIELD_PRSEG => st.serialize_field("prseg", &num(self.prseg.unwrap_or(0.0)))?,
                FIELD_U => st.serialize_field("u", &num(self.u.unwrap_or(0.0)))?,
                _ => {}
            }
        }
        st.end()
    }
}

/// The 12 leads of one table, as an object keyed like `LEADS`.
#[derive(Clone, Copy, Debug)]
pub struct Leads<T>([T; 12]);

impl<T> std::ops::Index<usize> for Leads<T> {
    type Output = T;

    fn index(&self, index: usize) -> &T {
        &self.0[index]
    }
}

impl<T: Serialize> Serialize for Leads<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(LEADS.len()))?;
        for (i, lead) in self.0.iter().enumerate() {
            map.serialize_entry(LEADS[i], lead)?;
        }
        map.end()
    }
}

/// Assigns the fields a `mod` sets on one lead, in the source's own order, noting each optional
/// field so the serialized object keeps JavaScript's key insertion order.
macro_rules! assign {
    ($target:expr, { $($field:ident : $value:expr),* $(,)? }) => {{
        let target = &mut $target;
        $( assign!(@field target, $field, $value); )*
    }};
    (@field $t:ident, p, $value:expr) => { $t.p = $value; };
    (@field $t:ident, q, $value:expr) => { $t.q = $value; };
    (@field $t:ident, r, $value:expr) => { $t.r = $value; };
    (@field $t:ident, s, $value:expr) => { $t.s = $value; };
    (@field $t:ident, t, $value:expr) => { $t.t = $value; };
    (@field $t:ident, rt, $value:expr) => { $t.rt = $value; $t.note(FIELD_RT); };
    (@field $t:ident, rw, $value:expr) => { $t.rw = $value; $t.note(FIELD_RW); };
    (@field $t:ident, r2, $value:expr) => { $t.r2 = $value; $t.note(FIELD_R2); };
    (@field $t:ident, r2t, $value:expr) => { $t.r2t = $value; $t.note(FIELD_R2T); };
    (@field $t:ident, r2w, $value:expr) => { $t.r2w = $value; $t.note(FIELD_R2W); };
    (@field $t:ident, s_t, $value:expr) => { $t.s_t = $value; $t.note(FIELD_ST); };
    (@field $t:ident, sw, $value:expr) => { $t.sw = $value; $t.note(FIELD_SW); };
    (@field $t:ident, tw1, $value:expr) => { $t.tw1 = $value; $t.note(FIELD_TW1); };
    (@field $t:ident, tw2, $value:expr) => { $t.tw2 = $value; $t.note(FIELD_TW2); };
    (@field $t:ident, st, $value:expr) => { $t.st = $value; $t.note(FIELD_ST_SEG); };
    (@field $t:ident, delta, $value:expr) => { $t.delta = $value; $t.note(FIELD_DELTA); };
    (@field $t:ident, prseg, $value:expr) => { $t.prseg = $value; $t.note(FIELD_PRSEG); };
    (@field $t:ident, u, $value:expr) => { $t.u = $value; $t.note(FIELD_U); };
}

fn mod_flutter(m: &mut Leads<Lead>) {
    for lead in m.0.iter_mut() {
        lead.t *= 0.4;
    }
}

fn mod_rbbb(m: &mut Leads<Lead>) {
    assign!(m.0[LEAD_V1], {
        q: 0.0, r: 0.25, rt: Some(0.2), s: -0.45, s_t: Some(0.45), r2: Some(0.85),
        r2t: Some(0.8), t: -0.2,
    });
    assign!(m.0[LEAD_V2], {
        r: 0.35, rt: Some(0.22), s: -0.7, s_t: Some(0.45), r2: Some(0.6), r2t: Some(0.8),
        t: -0.12,
    });
    assign!(m.0[LEAD_V3], { r2: Some(0.25), r2t: Some(0.82), t: 0.15 });
    for &lead in &[LEAD_I, LEAD_AVL, LEAD_V5, LEAD_V6] {
        assign!(m.0[lead], { r2: Some(-0.35), r2t: Some(0.8), r2w: Some(1.8) });
    }
    assign!(m.0[LEAD_II], { r2: Some(-0.12), r2t: Some(0.8) });
    assign!(m.0[LEAD_AVR], { r2: Some(0.35), r2t: Some(0.8) });
}

fn mod_lbbb(m: &mut Leads<Lead>) {
    for &lead in &[LEAD_I, LEAD_AVL, LEAD_V5, LEAD_V6] {
        assign!(m.0[lead], {
            q: 0.0, s: 0.0, r: 0.75, rt: Some(0.35), rw: Some(1.4), r2: Some(0.75),
            r2t: Some(0.7), r2w: Some(1.3), t: -0.3, st: Some(-0.1),
        });
    }
    assign!(m.0[LEAD_V1], {
        q: 0.0, r: 0.08, rt: Some(0.15), s: -1.3, s_t: Some(0.55), sw: Some(2.2),
        t: 0.35, st: Some(0.15),
    });
    assign!(m.0[LEAD_V2], {
        q: 0.0, r: 0.12, rt: Some(0.15), s: -1.7, s_t: Some(0.55), sw: Some(2.2),
        t: 0.45, st: Some(0.2),
    });
    assign!(m.0[LEAD_V3], {
        q: 0.0, r: 0.2, rt: Some(0.18), s: -1.2, s_t: Some(0.55), sw: Some(2.0),
        t: 0.35, st: Some(0.15),
    });
    assign!(m.0[LEAD_V4], {
        q: 0.0, r: 0.5, rw: Some(1.5), s: -0.5, s_t: Some(0.7), sw: Some(1.5), t: 0.1,
    });
    assign!(m.0[LEAD_II], { q: 0.0, r: 0.7, rw: Some(1.6), s: -0.05, t: 0.1 });
    assign!(m.0[LEAD_AVF], { q: 0.0, r: 0.45, rw: Some(1.6), s: -0.1, t: 0.05 });
    assign!(m.0[LEAD_III], { q: 0.0, r: 0.2, rw: Some(1.4), s: -0.25, t: 0.05 });
    assign!(m.0[LEAD_AVR], {
        q: 0.0, r: 0.0, s: -0.75, s_t: Some(0.5), sw: Some(2.0), t: 0.3, st: Some(0.05),
    });
}

fn mod_wpw(m: &mut Leads<Lead>) {
    for lead in m.0.iter_mut() {
        let sign = if lead.r + lead.s * 0.6 >= 0.0 {
            1.0
        } else {
            -1.0
        };
        lead.delta = Some(sign * 0.28);
        lead.note(FIELD_DELTA);
    }
    m.0[LEAD_AVR].delta = Some(-0.25);
    m.0[LEAD_AVR].note(FIELD_DELTA);
}

fn mod_antstemi(m: &mut Leads<Lead>) {
    let st = [
        (LEAD_V1, 0.2),
        (LEAD_V2, 0.4),
        (LEAD_V3, 0.45),
        (LEAD_V4, 0.35),
        (LEAD_V5, 0.12),
        (LEAD_I, 0.08),
        (LEAD_AVL, 0.1),
    ];
    for (lead, value) in st {
        m.0[lead].st = Some(value);
        m.0[lead].note(FIELD_ST_SEG);
    }
    for lead in [LEAD_V2, LEAD_V3, LEAD_V4] {
        m.0[lead].t += 0.35;
    }
    m.0[LEAD_V1].t = 0.3;
    for lead in [LEAD_II, LEAD_III, LEAD_AVF] {
        m.0[lead].st = Some(-0.12);
        m.0[lead].note(FIELD_ST_SEG);
    }
}

fn mod_infstemi(m: &mut Leads<Lead>) {
    assign!(m.0[LEAD_II], { st: Some(0.3), t: 0.55 });
    assign!(m.0[LEAD_III], { st: Some(0.4), t: 0.4 });
    assign!(m.0[LEAD_AVF], { st: Some(0.35), t: 0.45 });
    m.0[LEAD_I].st = Some(-0.12);
    m.0[LEAD_I].note(FIELD_ST_SEG);
    assign!(m.0[LEAD_AVL], { st: Some(-0.22), t: -0.1 });
    m.0[LEAD_V2].st = Some(-0.1);
    m.0[LEAD_V2].note(FIELD_ST_SEG);
    m.0[LEAD_V1].st = Some(-0.05);
    m.0[LEAD_V1].note(FIELD_ST_SEG);
}

fn mod_nstemi(m: &mut Leads<Lead>) {
    let st = [
        (LEAD_V3, -0.08),
        (LEAD_V4, -0.18),
        (LEAD_V5, -0.2),
        (LEAD_V6, -0.15),
        (LEAD_I, -0.08),
        (LEAD_II, -0.12),
        (LEAD_AVF, -0.1),
        (LEAD_III, -0.05),
        (LEAD_AVR, 0.1),
    ];
    for (lead, value) in st {
        m.0[lead].st = Some(value);
        m.0[lead].note(FIELD_ST_SEG);
    }
    assign!(m.0[LEAD_V4], { t: -0.12 });
    assign!(m.0[LEAD_V5], { t: -0.2 });
    assign!(m.0[LEAD_V6], { t: -0.18 });
    m.0[LEAD_I].t = -0.05;
}

fn mod_peric(m: &mut Leads<Lead>) {
    for lead in [LEAD_I, LEAD_II, LEAD_AVF, LEAD_V5, LEAD_V6] {
        assign!(m.0[lead], { st: Some(0.15), prseg: Some(-0.06) });
    }
    for lead in [LEAD_V2, LEAD_V3, LEAD_V4] {
        assign!(m.0[lead], { st: Some(0.2), prseg: Some(-0.06) });
    }
    m.0[LEAD_III].st = Some(0.05);
    m.0[LEAD_III].note(FIELD_ST_SEG);
    assign!(m.0[LEAD_AVL], { st: Some(0.08), prseg: Some(-0.03) });
    assign!(m.0[LEAD_AVR], { st: Some(-0.12), prseg: Some(0.06) });
}

fn mod_hyperk(m: &mut Leads<Lead>) {
    for lead in m.0.iter_mut() {
        lead.p *= 0.3;
        lead.t = if lead.t > 0.0 {
            (lead.t * 2.8 + 0.15).min(1.1)
        } else {
            lead.t * 2.5
        };
        lead.tw1 = Some(0.035);
        lead.note(FIELD_TW1);
        lead.tw2 = Some(0.03);
        lead.note(FIELD_TW2);
    }
}

fn mod_hypok(m: &mut Leads<Lead>) {
    for (index, lead) in m.0.iter_mut().enumerate() {
        lead.st = Some(if lead.t > 0.0 { -0.05 } else { 0.0 });
        lead.note(FIELD_ST_SEG);
        lead.t *= 0.25;
        lead.u = Some(if index == LEAD_V2 || index == LEAD_V3 {
            0.16
        } else {
            0.1
        });
        lead.note(FIELD_U);
    }
}

fn mod_lvh(m: &mut Leads<Lead>) {
    m.0[LEAD_V1].s = -2.0;
    m.0[LEAD_V2].s = -2.4;
    m.0[LEAD_V3].s = -1.2;
    m.0[LEAD_V5].r = 2.4;
    m.0[LEAD_V6].r = 2.0;
    m.0[LEAD_I].r = 0.9;
    m.0[LEAD_AVL].r = 1.1;
    for lead in [LEAD_I, LEAD_AVL, LEAD_V5, LEAD_V6] {
        assign!(m.0[lead], { st: Some(-0.1), t: -0.25 });
    }
    m.0[LEAD_V1].st = Some(0.08);
    m.0[LEAD_V1].note(FIELD_ST_SEG);
    m.0[LEAD_V2].st = Some(0.1);
    m.0[LEAD_V2].note(FIELD_ST_SEG);
}

fn mod_lqt(m: &mut Leads<Lead>) {
    for lead in m.0.iter_mut() {
        lead.tw1 = Some(0.075);
        lead.note(FIELD_TW1);
        lead.tw2 = Some(0.05);
        lead.note(FIELD_TW2);
    }
}

/// The rhythm parameters `r` of one condition.
#[derive(Clone, Copy)]
enum RhythmSpec {
    Sinus {
        rate: f64,
        pr: f64,
        pvc_every: Option<f64>,
    },
    Seq {
        atrial: f64,
        seq: &'static [Option<f64>],
    },
    Chb {
        atrial: f64,
        vent: f64,
    },
    Af,
    Flutter,
    Svt {
        rate: f64,
    },
    Vt {
        rate: f64,
    },
    Tdp,
    Vf,
    Asys,
}

const SEQ_WENCK: &[Option<f64>] = &[Some(0.16), Some(0.26), Some(0.32), None];
const SEQ_MOB2: &[Option<f64>] = &[Some(0.18), Some(0.18), Some(0.18), None];

impl RhythmSpec {
    fn name(self) -> &'static str {
        match self {
            Self::Sinus { .. } => "sinus",
            Self::Seq { .. } => "seq",
            Self::Chb { .. } => "chb",
            Self::Af => "af",
            Self::Flutter => "flutter",
            Self::Svt { .. } => "svt",
            Self::Vt { .. } => "vt",
            Self::Tdp => "tdp",
            Self::Vf => "vf",
            Self::Asys => "asys",
        }
    }

    fn baseline(self) -> Option<Base> {
        match self {
            Self::Af => Some(Base::Af),
            Self::Flutter => Some(Base::Flutter),
            Self::Vf => Some(Base::Vf),
            Self::Asys => Some(Base::Asys),
            _ => None,
        }
    }
}

type Mod = fn(&mut Leads<Lead>);

/// One entry of `CONDS`: the fields the model needs (the prose stays in the page).
struct Cond {
    id: &'static str,
    r: RhythmSpec,
    qrs: Option<f64>,
    qtc: Option<f64>,
    mods: Option<Mod>,
}

const fn cond(id: &'static str, r: RhythmSpec) -> Cond {
    Cond {
        id,
        r,
        qrs: None,
        qtc: None,
        mods: None,
    }
}

const fn sinus(rate: f64, pr: f64) -> RhythmSpec {
    RhythmSpec::Sinus {
        rate,
        pr,
        pvc_every: None,
    }
}

const fn with_qrs(mut c: Cond, qrs: f64) -> Cond {
    c.qrs = Some(qrs);
    c
}

const fn with_qtc(mut c: Cond, qtc: f64) -> Cond {
    c.qtc = Some(qtc);
    c
}

const fn with_mod(mut c: Cond, f: Mod) -> Cond {
    c.mods = Some(f);
    c
}

static CONDS: [Cond; 26] = [
    cond("normal", sinus(72.0, 0.16)),
    cond("brady", sinus(46.0, 0.16)),
    cond("tachy", sinus(118.0, 0.14)),
    cond("af", RhythmSpec::Af),
    with_mod(cond("flutter", RhythmSpec::Flutter), mod_flutter),
    cond("svt", RhythmSpec::Svt { rate: 180.0 }),
    cond(
        "pvc",
        RhythmSpec::Sinus {
            rate: 75.0,
            pr: 0.16,
            pvc_every: Some(4.0),
        },
    ),
    cond("vt", RhythmSpec::Vt { rate: 170.0 }),
    cond("tdp", RhythmSpec::Tdp),
    cond("vf", RhythmSpec::Vf),
    cond("asys", RhythmSpec::Asys),
    cond("avb1", sinus(70.0, 0.3)),
    cond(
        "wenck",
        RhythmSpec::Seq {
            atrial: 80.0,
            seq: SEQ_WENCK,
        },
    ),
    with_qrs(
        cond(
            "mob2",
            RhythmSpec::Seq {
                atrial: 80.0,
                seq: SEQ_MOB2,
            },
        ),
        0.11,
    ),
    cond(
        "chb",
        RhythmSpec::Chb {
            atrial: 80.0,
            vent: 38.0,
        },
    ),
    with_mod(with_qrs(cond("rbbb", sinus(72.0, 0.16)), 0.14), mod_rbbb),
    with_mod(with_qrs(cond("lbbb", sinus(72.0, 0.16)), 0.15), mod_lbbb),
    with_mod(with_qrs(cond("wpw", sinus(72.0, 0.09)), 0.12), mod_wpw),
    with_mod(cond("antstemi", sinus(78.0, 0.16)), mod_antstemi),
    with_mod(cond("infstemi", sinus(62.0, 0.17)), mod_infstemi),
    with_mod(cond("nstemi", sinus(88.0, 0.16)), mod_nstemi),
    with_mod(cond("peric", sinus(92.0, 0.16)), mod_peric),
    with_mod(with_qrs(cond("hyperk", sinus(70.0, 0.2)), 0.13), mod_hyperk),
    with_mod(cond("hypok", sinus(72.0, 0.16)), mod_hypok),
    with_mod(with_qrs(cond("lvh", sinus(72.0, 0.16)), 0.1), mod_lvh),
    with_mod(with_qtc(cond("lqt", sinus(62.0, 0.16)), 0.56), mod_lqt),
];

// ------------------------------------------------------------------------------ model

/// `MORPH` and `VM`.
struct Model {
    morph: Leads<Lead>,
    vm: Leads<Lead>,
}

/// `buildMorph`: the base table, the per-lead ventricular defaults, and the condition's `mod`.
fn build_morph(c: &Cond) -> Model {
    let qrs = or_num(c.qrs, 0.09);
    let mut morph = Leads(std::array::from_fn(|i| {
        let b = BASE[i];
        Lead {
            p: b[0],
            q: b[1],
            r: b[2],
            s: b[3],
            t: b[4],
            qrs,
            ..Lead::default()
        }
    }));
    if let Some(f) = c.mods {
        f(&mut morph);
    }
    for lead in morph.0.iter_mut() {
        lead.qrs = qrs;
    }
    let vm = Leads(std::array::from_fn(|i| Lead {
        q: 0.0,
        r: VS[i] * 0.9,
        rt: Some(0.45),
        rw: Some(1.6),
        s: 0.0,
        t: -VS[i] * 0.4,
        tw1: Some(0.07),
        tw2: Some(0.05),
        st: Some(-VS[i] * 0.08),
        ..Lead::default()
    }));
    Model { morph, vm }
}

/// mulberry32: every intermediate is 32-bit, as `Math.imul`, `|0` and `>>>` make it.
struct Mulberry32 {
    seed: i32,
}

impl Mulberry32 {
    fn new(seed: i32) -> Self {
        Self { seed }
    }

    fn next(&mut self) -> f64 {
        self.seed = self.seed.wrapping_add(0x6D2B_79F5_u32 as i32);
        let seed = self.seed;
        let mut t = (seed ^ ((seed as u32) >> 15) as i32).wrapping_mul(seed | 1);
        let adjust = (t ^ ((t as u32) >> 7) as i32).wrapping_mul(t | 61);
        t = t.wrapping_add(adjust) ^ t;
        (((t ^ ((t as u32) >> 14) as i32) as u32) as f64) / 4_294_967_296.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    N,
    Pvc,
    Esc,
    Vt,
    Tdp,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::N => "n",
            Self::Pvc => "pvc",
            Self::Esc => "esc",
            Self::Vt => "vt",
            Self::Tdp => "tdp",
        }
    }
}

struct Atrial {
    t: f64,
    c: f64,
}

struct VBeat {
    t0: f64,
    kind: Kind,
    pr: f64,
    qt: f64,
    d: f64,
    amp: Option<f64>,
}

#[derive(Clone, Copy)]
enum Base {
    Af,
    Flutter,
    Vf,
    Asys,
}

/// `RH`: the atrial and ventricular event lists plus the baseline generator.
struct RhythmData {
    a: Vec<Atrial>,
    v: Vec<VBeat>,
    base: Option<Base>,
}

fn push_beat(v: &mut Vec<VBeat>, t0: f64, kind: Kind, pr: f64) -> usize {
    v.push(VBeat {
        t0,
        kind,
        pr,
        qt: 0.0,
        d: 0.0,
        amp: None,
    });
    v.len() - 1
}

/// `genRhythm`: every rhythm type, then the `qt`/`D` post-pass and the baseline kind.
fn gen_rhythm(c: &Cond) -> RhythmData {
    let mut rnd = Mulberry32::new(7);
    let mut a: Vec<Atrial> = Vec::new();
    let mut v: Vec<VBeat> = Vec::new();
    match c.r {
        RhythmSpec::Sinus {
            rate,
            pr,
            pvc_every,
        } => {
            let rr = 60.0 / rate;
            let mut t = 0.3;
            let mut i: i64 = 0;
            while t < LOOP {
                let jit = 1.0 + (rnd.next() - 0.5) * 0.04;
                let pvc =
                    matches!(pvc_every, Some(p) if (i as f64) % p == p - 1.0 && !v.is_empty());
                if pvc {
                    let last = v[v.len() - 1].t0;
                    push_beat(&mut v, last + 0.6 * rr, Kind::Pvc, 0.0);
                } else {
                    a.push(Atrial { t, c: 1.0 });
                    push_beat(&mut v, t + pr, Kind::N, pr);
                }
                t += rr * jit;
                i += 1;
            }
        }
        RhythmSpec::Seq { atrial, seq } => {
            let rr = 60.0 / atrial;
            let mut t = 0.3;
            let mut i = 0usize;
            while t < LOOP {
                let pr = seq[i % seq.len()];
                a.push(Atrial {
                    t,
                    c: if pr.is_some() { 1.0 } else { 0.0 },
                });
                if let Some(pr) = pr {
                    push_beat(&mut v, t + pr, Kind::N, pr);
                }
                t += rr;
                i += 1;
            }
        }
        RhythmSpec::Chb { atrial, vent } => {
            let mut t = 0.25;
            while t < LOOP {
                a.push(Atrial { t, c: 0.0 });
                t += 60.0 / atrial;
            }
            let mut t = 0.7;
            while t < LOOP {
                push_beat(&mut v, t, Kind::Esc, 0.0);
                t += 60.0 / vent;
            }
        }
        RhythmSpec::Af => {
            let mut t = 0.3;
            while t < LOOP {
                push_beat(&mut v, t, Kind::N, 0.0);
                t += 0.42 + rnd.next() * 0.62;
            }
        }
        RhythmSpec::Flutter => {
            let mut t = 0.17;
            while t < LOOP {
                push_beat(&mut v, t, Kind::N, 0.0);
                t += 0.8;
            }
        }
        RhythmSpec::Svt { rate } => {
            let mut t = 0.2;
            while t < LOOP {
                push_beat(&mut v, t, Kind::N, 0.0);
                t += 60.0 / rate;
            }
        }
        RhythmSpec::Vt { rate } => {
            let mut t = 0.2;
            while t < LOOP {
                push_beat(&mut v, t, Kind::Vt, 0.0);
                t += 60.0 / rate;
            }
            let mut t = 0.45;
            while t < LOOP {
                a.push(Atrial { t, c: 0.0 });
                t += 0.8;
            }
        }
        RhythmSpec::Tdp => {
            let mut t = 0.2;
            while t < LOOP {
                let at = push_beat(&mut v, t, Kind::Tdp, 0.0);
                let mut amp = (2.0 * PI * t / 2.8).cos();
                if amp.abs() < 0.25 {
                    amp = 0.25 * if amp < 0.0 { -1.0 } else { 1.0 };
                }
                v[at].amp = Some(amp);
                t += 0.24 + rnd.next() * 0.06;
            }
        }
        RhythmSpec::Vf | RhythmSpec::Asys => {}
    }
    let qtc = or_num(c.qtc, 0.40);
    let qrs = or_num(c.qrs, 0.09);
    for i in 0..v.len() {
        let rr = if i > 0 {
            v[i].t0 - v[i - 1].t0
        } else {
            match v.get(1) {
                Some(second) => second.t0 - v[0].t0,
                None => 0.83,
            }
        };
        v[i].qt = if v[i].kind == Kind::N {
            (qtc * rr.sqrt()).clamp(0.24, 0.62)
        } else {
            (0.44 * rr.sqrt()).clamp(0.24, 0.46)
        };
        v[i].d = if v[i].kind == Kind::N {
            qrs
        } else if v[i].kind == Kind::Esc {
            0.14
        } else {
            0.16
        };
    }
    RhythmData {
        a,
        v,
        base: c.r.baseline(),
    }
}

// ------------------------------------------------------------------------------ signal

/// `G`.
fn g(x: f64, s: f64) -> f64 {
    (-(x * x) / (2.0 * s * s)).exp()
}

/// `ss`.
fn ss(x: f64, a: f64, b: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn prop_error(name: &str) -> String {
    format!("Cannot read properties of undefined (reading '{name}')")
}

fn lead_index(lead: &Value) -> Option<usize> {
    let key = match lead {
        Value::String(s) => s.clone(),
        other => js_to_string(other),
    };
    LEADS.iter().position(|name| *name == key)
}

/// `lb`: the first index whose event time is not below `x`.
fn lb_t(a: &[Atrial], x: f64) -> usize {
    let (mut lo, mut hi) = (0usize, a.len());
    while lo < hi {
        let mid = (lo + hi) >> 1;
        if a[mid].t < x {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

fn lb_t0(v: &[VBeat], x: f64) -> usize {
    let (mut lo, mut hi) = (0usize, v.len());
    while lo < hi {
        let mid = (lo + hi) >> 1;
        if v[mid].t0 < x {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

/// `vbeat`. `lead` is `None` when the lead is not in the table: the source then reads a property
/// of `undefined` at a point that depends on the beat, so that is where this returns the error.
fn vbeat(model: &Model, lead: Option<usize>, v: &VBeat, t: f64) -> Result<f64, String> {
    let dt = t - v.t0;
    if dt < -0.36 || dt > 0.8 {
        return Ok(0.0);
    }
    let n = v.kind == Kind::N;
    let m = match lead {
        Some(index) => Some(if n {
            &model.morph[index]
        } else {
            &model.vm[index]
        }),
        None => None,
    };
    let d = v.d;
    let mut y = 0.0;
    if n {
        let m = m.ok_or_else(|| prop_error("prseg"))?;
        if let Some(prseg) = truthy(m.prseg)
            && v.pr > 0.0
        {
            y += prseg * ss(dt, -v.pr + 0.1, -v.pr + 0.13) * (1.0 - ss(dt, -0.02, 0.0));
        }
    }
    if dt > -0.06 {
        let Some(m) = m else {
            return Err(prop_error("q"));
        };
        if n && let Some(delta) = truthy(m.delta) {
            y += delta * g(dt - 0.025, 0.02);
        }
        y += m.q * g(dt - d * 0.18, d * 0.07)
            + m.r * g(dt - d * or_num(m.rt, 0.42), d * 0.1 * or_num(m.rw, 1.0))
            + m.s * g(dt - d * or_num(m.s_t, 0.68), d * 0.08 * or_num(m.sw, 1.0));
        if let Some(r2) = truthy(m.r2) {
            y += r2 * g(dt - d * or_num(m.r2t, 0.85), d * 0.09 * or_num(m.r2w, 1.0));
        }
        let tw1 = or_num(m.tw1, 0.06);
        let tw2 = or_num(m.tw2, 0.042);
        let tc = v.qt - 2.2 * tw2;
        y += m.t
            * if dt < tc {
                g(dt - tc, tw1)
            } else {
                g(dt - tc, tw2)
            };
        if let Some(st) = truthy(m.st) {
            y += st * ss(dt, d - 0.01, d + 0.02) * (1.0 - ss(dt, tc, tc + 2.0 * tw2));
        }
        if let Some(u) = truthy(m.u) {
            y += u * g(dt - (v.qt + 0.08), 0.035);
        }
    }
    Ok(if v.kind == Kind::Tdp {
        y * v.amp.unwrap_or(0.0) * 1.3
    } else {
        y
    })
}

/// The lead's amplitude in the baseline tables; `undefined` in the source, so `NaN` here.
fn table(table: [f64; 12], lead: Option<usize>) -> f64 {
    match lead {
        Some(index) => table[index],
        None => f64::NAN,
    }
}

/// The `base` function of one rhythm, for one time.
fn base_value(lead: Option<usize>, base: Base, t: f64) -> f64 {
    match base {
        Base::Af => {
            let a = table(AFS, lead);
            let phase = 2.0 * PI;
            a * 0.05
                * ((phase * 5.7 * t + 1.0).sin() * 0.6 * (1.0 + 0.4 * (phase * 0.37 * t).sin())
                    + (phase * 7.3 * t + 2.0).sin() * 0.5
                    + (phase * 9.1 * t).sin() * 0.3 * (1.0 + 0.5 * (phase * 0.23 * t + 1.0).sin()))
        }
        Base::Flutter => {
            let vs = table(FLS, lead);
            let ph = ((t / 0.2) % 1.0 + 1.0) % 1.0;
            let s = if ph < 0.75 {
                0.5 - ph / 0.75
            } else {
                -0.5 + (ph - 0.75) / 0.25
            };
            vs * 0.38 * s
        }
        Base::Vf => {
            let vs = table(VS, lead);
            let phase = 2.0 * PI;
            let sign = if vs > 0.0 { 1.0 } else { -1.0 };
            sign * (0.55 + 0.25 * vs.abs())
                * 0.5
                * ((phase * 4.3 * t + 0.5).sin() * (0.6 + 0.4 * (phase * 0.31 * t).sin())
                    + 0.7
                        * (phase * 5.6 * t + 1.7).sin()
                        * (0.5 + 0.5 * (phase * 0.17 * t + 2.0).sin())
                    + 0.5 * (phase * 3.1 * t + 0.3).sin()
                    + 0.3 * (phase * 7.2 * t).sin())
        }
        Base::Asys => 0.015 * (2.0 * PI * 0.25 * t).sin(),
    }
}

/// `sig`: the P waves, the ventricular beats and the baseline, added in that order.
fn sig(model: &Model, rh: &RhythmData, lead: &Value, t: f64) -> Result<f64, String> {
    let index = lead_index(lead);
    let mut y = 0.0;
    let a = &rh.a;
    let mut i = lb_t(a, t - 0.2);
    while i < a.len() && a[i].t < t + 0.05 {
        let p = match index {
            Some(index) => model.morph[index].p,
            None => return Err(prop_error("p")),
        };
        y += p * g(t - a[i].t - 0.05, 0.022);
        i += 1;
    }
    let v = &rh.v;
    let mut j = lb_t0(v, t - 0.8);
    while j < v.len() && v[j].t0 < t + 0.37 {
        y += vbeat(model, index, &v[j], t)?;
        j += 1;
    }
    if let Some(base) = rh.base {
        y += base_value(index, base, t);
    }
    Ok(y)
}

// ------------------------------------------------------------------------------ recording API

/// The condition whose `id` is exactly `cond`, as `CONDS.find` with `===` compares it.
fn find_cond(cond: &Value) -> Option<&'static Cond> {
    let Value::String(id) = cond else {
        return None;
    };
    CONDS.iter().find(|c| c.id == id.as_str())
}

fn unknown_condition(cond: &Value) -> String {
    format!("unknown condition: {}", js_to_string(cond))
}

/// The `times` array of `.map`; anything else fails the way the source does.
fn times_of(times: &Value) -> Result<&Vec<Value>, String> {
    match times {
        Value::Array(items) => Ok(items),
        Value::Null => Err("Cannot read properties of null (reading 'map')".to_string()),
        other if crate::js::is_undefined(other) => {
            Err("Cannot read properties of undefined (reading 'map')".to_string())
        }
        _ => Err("times.map is not a function".to_string()),
    }
}

/// The morphology and ventricular-morph tables for one condition.
pub struct MorphologyOutput {
    pub morphology: Leads<Lead>,
    pub ventricular: VentricularTable,
}

/// `VM`: the per-lead ventricular morphology, whose fields differ from the atrial table (no `p`,
/// no `qrs`, no `mod` extras).
pub struct VentricularTable(Leads<Lead>);

impl Serialize for VentricularTable {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(LEADS.len()))?;
        for (i, lead) in self.0.0.iter().enumerate() {
            map.serialize_entry(LEADS[i], &VentricularLead(lead))?;
        }
        map.end()
    }
}

struct VentricularLead<'a>(&'a Lead);

impl Serialize for VentricularLead<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let lead = self.0;
        let mut st = serializer.serialize_struct("VentricularLead", 9)?;
        st.serialize_field("q", &num(lead.q))?;
        st.serialize_field("r", &num(lead.r))?;
        st.serialize_field("rt", &num(or_num(lead.rt, 0.0)))?;
        st.serialize_field("rw", &num(or_num(lead.rw, 0.0)))?;
        st.serialize_field("s", &num(lead.s))?;
        st.serialize_field("t", &num(lead.t))?;
        st.serialize_field("tw1", &num(or_num(lead.tw1, 0.0)))?;
        st.serialize_field("tw2", &num(or_num(lead.tw2, 0.0)))?;
        st.serialize_field("st", &num(or_num(lead.st, 0.0)))?;
        st.end()
    }
}

impl Serialize for MorphologyOutput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut st = serializer.serialize_struct("Morphology", 2)?;
        st.serialize_field("morphology", &self.morphology)?;
        st.serialize_field("ventricular", &self.ventricular)?;
        st.end()
    }
}

pub struct AtrialOut {
    t: Num,
    c: Num,
}

impl Serialize for AtrialOut {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut st = serializer.serialize_struct("Atrial", 2)?;
        st.serialize_field("t", &self.t)?;
        st.serialize_field("c", &self.c)?;
        st.end()
    }
}

pub struct VentricularOut {
    t0: Num,
    kind: &'static str,
    pr: Num,
    qt: Num,
    d: Num,
    amp: Num,
}

impl Serialize for VentricularOut {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut st = serializer.serialize_struct("Ventricular", 6)?;
        st.serialize_field("t0", &self.t0)?;
        st.serialize_field("kind", self.kind)?;
        st.serialize_field("pr", &self.pr)?;
        st.serialize_field("qt", &self.qt)?;
        st.serialize_field("D", &self.d)?;
        st.serialize_field("amp", &self.amp)?;
        st.end()
    }
}

/// The rhythm event lists for one condition, with the baseline kind named.
pub struct RhythmOutput {
    kind: &'static str,
    atrial: Vec<AtrialOut>,
    ventricular: Vec<VentricularOut>,
    has_baseline: bool,
}

impl Serialize for RhythmOutput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut st = serializer.serialize_struct("Rhythm", 4)?;
        st.serialize_field("type", self.kind)?;
        st.serialize_field("atrial", &self.atrial)?;
        st.serialize_field("ventricular", &self.ventricular)?;
        st.serialize_field("hasBaseline", &self.has_baseline)?;
        st.end()
    }
}

/// `conditionIds`.
pub fn condition_ids() -> Vec<&'static str> {
    CONDS.iter().map(|c| c.id).collect()
}

/// `leadIds`.
pub fn lead_ids() -> Vec<&'static str> {
    LEADS.to_vec()
}

/// `rngValues`.
pub fn rng_values(seed: Value, count: Value) -> Vec<Num> {
    let mut next = Mulberry32::new(to_int32(js_to_number(&seed)));
    let count = js_to_number(&count);
    let mut out = Vec::new();
    let mut i: i64 = 0;
    while (i as f64) < count {
        out.push(num(next.next()));
        i += 1;
    }
    out
}

/// `morphology`.
pub fn morphology(cond_id: Value) -> Result<MorphologyOutput, String> {
    let c = find_cond(&cond_id).ok_or_else(|| unknown_condition(&cond_id))?;
    let model = build_morph(c);
    Ok(MorphologyOutput {
        morphology: model.morph,
        ventricular: VentricularTable(model.vm),
    })
}

/// `rhythm`.
pub fn rhythm(cond_id: Value) -> Result<RhythmOutput, String> {
    let c = find_cond(&cond_id).ok_or_else(|| unknown_condition(&cond_id))?;
    let rh = gen_rhythm(c);
    Ok(RhythmOutput {
        kind: c.r.name(),
        atrial: rh
            .a
            .iter()
            .map(|a| AtrialOut {
                t: num(a.t),
                c: num(a.c),
            })
            .collect(),
        ventricular: rh
            .v
            .iter()
            .map(|v| VentricularOut {
                t0: num(v.t0),
                kind: v.kind.name(),
                pr: num(v.pr),
                qt: num(v.qt),
                d: num(v.d),
                amp: num(v.amp.unwrap_or(0.0)),
            })
            .collect(),
        has_baseline: rh.base.is_some(),
    })
}

/// `sampleSeries`.
pub fn sample_series(cond_id: Value, lead: Value, times: Value) -> Result<Vec<Num>, String> {
    let c = find_cond(&cond_id).ok_or_else(|| unknown_condition(&cond_id))?;
    let model = build_morph(c);
    let rh = gen_rhythm(c);
    let items = times_of(&times)?;
    let mut out = Vec::with_capacity(items.len());
    for t in items {
        out.push(num(sig(&model, &rh, &lead, js_to_number(t))?));
    }
    Ok(out)
}

/// `baselineSeries`.
pub fn baseline_series(cond_id: Value, lead: Value, times: Value) -> Result<Vec<Num>, String> {
    let c = find_cond(&cond_id).ok_or_else(|| unknown_condition(&cond_id))?;
    let rh = gen_rhythm(c);
    let items = times_of(&times)?;
    let mut out = Vec::with_capacity(items.len());
    match rh.base {
        None => {
            for _ in items {
                out.push(num(0.0));
            }
        }
        Some(base) => {
            let index = lead_index(&lead);
            for t in items {
                out.push(num(base_value(index, base, js_to_number(t))));
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn value(v: &impl Serialize) -> Value {
        match serde_json::to_value(v) {
            Ok(value) => value,
            Err(error) => json!({ "serialize error": error.to_string() }),
        }
    }

    fn morph(cond: &str) -> Model {
        match find_cond(&Value::String(cond.to_string())) {
            Some(c) => build_morph(c),
            None => Model {
                morph: Leads([Lead::default(); 12]),
                vm: Leads([Lead::default(); 12]),
            },
        }
    }

    #[test]
    fn numbers_are_printed_like_json_stringify() {
        assert_eq!(value(&Num(1.0)), json!(1));
        assert_eq!(value(&Num(-2.0)), json!(-2));
        assert_eq!(value(&Num(0.5)), json!(0.5));
        assert_eq!(value(&Num(0.30000000000000004)), json!(0.30000000000000004));
        assert_eq!(value(&Num(-0.0)), json!({ "$num": "-0" }));
        assert_eq!(value(&Num(f64::NAN)), json!({ "$num": "NaN" }));
        assert_eq!(value(&Num(f64::INFINITY)), json!({ "$num": "Infinity" }));
    }

    #[test]
    fn mulberry32_matches_the_page_rng() {
        let mut zero = Mulberry32::new(0);
        assert_eq!(zero.next(), 0.26642920868471265);
        let mut seven = Mulberry32::new(7);
        assert_eq!(seven.next(), 0.011704753153026104);
        let mut one = Mulberry32::new(1);
        assert_eq!(one.next(), 0.6270739405881613);
        // `seed | 0` is ToInt32: 2^31 stays, 2^32 wraps to 0, NaN becomes 0.
        assert_eq!(to_int32(2_147_483_647.0), 2_147_483_647);
        assert_eq!(to_int32(-2_147_483_648.0), i32::MIN);
        assert_eq!(to_int32(4_294_967_296.0), 0);
        assert_eq!(to_int32(f64::NAN), 0);
    }

    #[test]
    fn rng_values_coerces_like_js() {
        let empty = || Value::Array(Vec::new());
        assert_eq!(rng_values(Value::Null, empty()).len(), 0);
        assert_eq!(
            rng_values(Value::Bool(true), Value::Bool(true)),
            vec![Num(0.6270739405881613)]
        );
        assert_eq!(rng_values(json!({}), json!([1, 2, 3])), Vec::<Num>::new());
        assert_eq!(
            rng_values(json!([1, 2, 3]), Value::Bool(true)),
            vec![Num(0.26642920868471265)]
        );
    }

    #[test]
    fn morphology_carries_only_the_fields_a_mod_sets() {
        let normal = morph("normal");
        let shape = value(&normal.morph[LEAD_I]);
        assert_eq!(
            shape,
            json!({"p":0.08,"q":-0.04,"r":0.55,"s":-0.08,"t":0.2,"qrs":0.09})
        );
        let rbbb = morph("rbbb");
        let v1 = value(&rbbb.morph[LEAD_V1]);
        assert_eq!(
            v1,
            json!({"p":0.06,"q":0,"r":0.25,"s":-0.45,"t":-0.2,"qrs":0.14,
                   "rt":0.2,"sT":0.45,"r2":0.85,"r2t":0.8})
        );
        let hyperk = morph("hyperk");
        assert_eq!(value(&hyperk.morph[LEAD_I]).get("tw1"), Some(&json!(0.035)));
        let hypok = morph("hypok");
        assert_eq!(value(&hypok.morph[LEAD_AVR]).get("st"), Some(&json!(0)));
        assert_eq!(value(&hypok.morph[LEAD_V2]).get("u"), Some(&json!(0.16)));
        let lvh = morph("lvh");
        assert_eq!(value(&lvh.morph[LEAD_V5]).get("r"), Some(&json!(2.4)));
    }

    #[test]
    fn ventricular_table_has_its_own_fields() {
        let output = match morphology(Value::String("normal".to_string())) {
            Ok(output) => output,
            Err(_) => return,
        };
        assert_eq!(
            value(&output.ventricular).get("I"),
            Some(&json!({"q":0,"r":0.54,"rt":0.45,"rw":1.6,"s":0,"t":-0.24,
                         "tw1":0.07,"tw2":0.05,"st":-0.048}))
        );
    }

    #[test]
    fn flutter_scales_every_t_wave_and_ventricular_defaults_hold() {
        let flutter = morph("flutter");
        assert_eq!(value(&flutter.morph[LEAD_II]).get("t"), Some(&json!(0.12)));
        let output = match morphology(Value::String("flutter".to_string())) {
            Ok(output) => output,
            Err(_) => return,
        };
        let ventricular = value(&output.ventricular);
        let iii = ventricular.get("III");
        assert_eq!(iii.and_then(|lead| lead.get("r")), Some(&json!(0.81)));
        assert_eq!(
            iii.and_then(|lead| lead.get("st")),
            Some(&json!(-0.07200000000000001))
        );
    }

    #[test]
    fn conditions_keep_page_order_and_cover_every_lead() {
        let ids = condition_ids();
        assert_eq!(ids.len(), 26);
        assert_eq!(ids[0], "normal");
        assert_eq!(ids[25], "lqt");
        assert_eq!(lead_ids(), LEADS.to_vec());
    }

    #[test]
    fn unknown_condition_messages_mirror_js_string_coercion() {
        assert_eq!(
            unknown_condition(&json!({})),
            "unknown condition: [object Object]"
        );
        assert_eq!(unknown_condition(&json!(null)), "unknown condition: null");
        assert_eq!(unknown_condition(&json!(0)), "unknown condition: 0");
        assert_eq!(
            unknown_condition(&json!([3, 1, 2])),
            "unknown condition: 3,1,2"
        );
        assert_eq!(
            unknown_condition(&json!(["a", 1])),
            "unknown condition: a,1"
        );
        assert_eq!(unknown_condition(&json!([])), "unknown condition: ");
        assert!(morphology(json!(true)).is_err());
        assert_eq!(
            morphology(json!({"a": "b"})).err().unwrap_or_default(),
            "unknown condition: [object Object]"
        );
    }

    #[test]
    fn an_unknown_lead_throws_where_the_source_reads_a_property() {
        let error = sample_series(
            Value::String("normal".to_string()),
            Value::String("XX".to_string()),
            json!([0.5]),
        );
        assert_eq!(
            error.err().unwrap_or_default(),
            "Cannot read properties of undefined (reading 'p')"
        );
        // No P wave in the window and the beat is before the QRS: `m.q` is read first.
        let error = sample_series(
            Value::String("normal".to_string()),
            json!(["XX"]),
            json!([0.4]),
        );
        assert!(error.is_err());
        // A baseline-only rhythm never reads the lead table in `sig`.
        let vf = sample_series(
            Value::String("vf".to_string()),
            Value::String("XX".to_string()),
            json!([0.0]),
        );
        assert!(vf.ok().is_some_and(|v| v[0].value().is_nan()));
        // Without a baseline, `baselineSeries` ignores the lead completely.
        let zeros = baseline_series(
            Value::String("normal".to_string()),
            Value::String("XX".to_string()),
            json!([0.0, 1.0]),
        );
        assert_eq!(zeros.ok(), Some(vec![Num(0.0), Num(0.0)]));
    }

    #[test]
    fn times_must_be_an_array_like_map() {
        let bad = sample_series(
            Value::String("normal".to_string()),
            json!("II"),
            Value::Null,
        );
        assert_eq!(
            bad.err().unwrap_or_default(),
            "Cannot read properties of null (reading 'map')"
        );
        let bad = baseline_series(
            Value::String("normal".to_string()),
            json!("II"),
            Value::String("x".to_string()),
        );
        assert_eq!(bad.err().unwrap_or_default(), "times.map is not a function");
    }

    #[test]
    fn rhythm_post_pass_sets_qt_and_width() {
        let c = match find_cond(&Value::String("normal".to_string())) {
            Some(c) => c,
            None => return,
        };
        let rh = gen_rhythm(c);
        assert_eq!(rh.a.len(), rh.v.len());
        assert_eq!(rh.v[0].d, 0.09);
        let expected = 0.4 * (rh.v[1].t0 - rh.v[0].t0).sqrt();
        assert!((rh.v[0].qt - expected).abs() < 1e-15);
        let esc = match find_cond(&Value::String("chb".to_string())) {
            Some(c) => gen_rhythm(c),
            None => return,
        };
        assert!(esc.v.iter().all(|v| v.kind == Kind::Esc && v.d == 0.14));
        assert!(gen_rhythm(&CONDS[9]).base.is_some());
        assert!(gen_rhythm(&CONDS[0]).base.is_none());
    }

    #[test]
    fn signal_adds_p_wave_and_ventricular_beat() {
        let c = match find_cond(&Value::String("normal".to_string())) {
            Some(c) => c,
            None => return,
        };
        let model = build_morph(c);
        let rh = gen_rhythm(c);
        let lead = Value::String("II".to_string());
        let at_p = sig(&model, &rh, &lead, 0.3).unwrap_or(f64::NAN);
        // The P wave peaks .05 s after the atrial event; no ventricular beat reads a morphology
        // field this early, so the sum is that one gaussian.
        let ii = 0.15 * g(0.3 - 0.3 - 0.05, 0.022);
        assert!((at_p - ii).abs() < 1e-12, "{at_p} vs {ii}");
        let flat = sig(&model, &rh, &lead, 0.0).unwrap_or(f64::NAN);
        assert_eq!(flat, 0.0);
    }
}
