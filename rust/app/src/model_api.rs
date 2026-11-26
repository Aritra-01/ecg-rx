//! The one door between the labs and the model crates.
//!
//! The model crate speaks in its own types (a `Num` wrapper, per-lead tables whose
//! fields are private). Everything above this file deals in `f64` and `&str`, so a
//! change inside the port cannot ripple through the drawing code.

use serde_json::{json, Value};

/// Lead names, in the page's order.
pub fn leads() -> Vec<&'static str> {
    model_rs::port::lead_ids()
}

/// Condition ids, in the page's order.
pub fn conditions() -> Vec<&'static str> {
    model_rs::port::condition_ids()
}

/// `sig(lead, t)` for every time given, after binding one condition.
///
/// An unknown condition or lead yields an empty series: the page never asks for
/// one, and a failed draw is better than a panic in a browser tab.
pub fn sample(cond: &str, lead: &str, times: &[f64]) -> Vec<f64> {
    call(
        model_rs::port::sample_series(Value::from(cond), Value::from(lead), Value::from(times.to_vec())),
    )
}

/// The rhythm's baseline contribution alone (flutter waves, fibrillation noise,
/// the flat line of asystole), for the rhythms that have one.
pub fn baseline(cond: &str, lead: &str, times: &[f64]) -> Vec<f64> {
    call(
        model_rs::port::baseline_series(Value::from(cond), Value::from(lead), Value::from(times.to_vec())),
    )
}

/// Whether a condition has a baseline at all — the conductor uses it to decide
/// whether to hide the atrial dots.
pub fn rhythm_summary(cond: &str) -> Option<RhythmSummary> {
    let value = model_rs::port::rhythm(Value::from(cond)).ok()?;
    let json = serde_json::to_value(value).ok()?;
    Some(RhythmSummary {
        kind: json.get("type").and_then(Value::as_str).unwrap_or_default().to_string(),
        atrial: json
            .get("atrial")
            .and_then(Value::as_array)
            .map(|events| events.iter().filter_map(|e| e.get("t").and_then(Value::as_f64)).collect())
            .unwrap_or_default(),
        ventricular: json
            .get("ventricular")
            .and_then(Value::as_array)
            .map(|events| events.iter().filter_map(|e| e.get("t0").and_then(Value::as_f64)).collect())
            .unwrap_or_default(),
        has_baseline: json.get("hasBaseline").and_then(Value::as_bool).unwrap_or(false),
    })
}

/// What the page's own `rhythm(condId)` answers, in plain numbers.
pub struct RhythmSummary {
    pub kind: String,
    pub atrial: Vec<f64>,
    pub ventricular: Vec<f64>,
    pub has_baseline: bool,
}

fn call(result: Result<Vec<model_rs::port::Num>, String>) -> Vec<f64> {
    match result {
        Ok(values) => match serde_json::to_value(values) {
            Ok(Value::Array(items)) => items.iter().filter_map(Value::as_f64).collect(),
            _ => Vec::new(),
        },
        Err(_) => Vec::new(),
    }
}

/// JSON for the parts of the page that need a whole table at once (the 12-lead
/// grid draws from `morphology`, which carries optional fields).
pub fn morphology_json(cond: &str) -> Value {
    model_rs::port::morphology(Value::from(cond))
        .ok()
        .and_then(|value| serde_json::to_value(value).ok())
        .unwrap_or_else(|| json!({}))
}
