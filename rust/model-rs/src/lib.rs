//! JS bindings for `model/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

/// `conditionIds`.
fn condition_ids_inner() -> Result<String, String> {
    let out = port::condition_ids();
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "conditionIds")]
pub fn condition_ids() -> Result<String, JsError> {
    condition_ids_inner().map_err(|e| JsError::new(&e))
}

/// `leadIds`.
fn lead_ids_inner() -> Result<String, String> {
    let out = port::lead_ids();
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "leadIds")]
pub fn lead_ids() -> Result<String, JsError> {
    lead_ids_inner().map_err(|e| JsError::new(&e))
}

/// `rngValues`.
fn rng_values_inner(seed: String, count: String) -> Result<String, String> {
    let seed = crate::js::from_json(&seed)?;
    let count = crate::js::from_json(&count)?;
    let out = port::rng_values(seed, count);
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "rngValues")]
pub fn rng_values(seed: String, count: String) -> Result<String, JsError> {
    rng_values_inner(seed, count).map_err(|e| JsError::new(&e))
}

/// `morphology`.
fn morphology_inner(cond_id: String) -> Result<String, String> {
    let cond_id = crate::js::from_json(&cond_id)?;
    let out = port::morphology(cond_id)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "morphology")]
pub fn morphology(cond_id: String) -> Result<String, JsError> {
    morphology_inner(cond_id).map_err(|e| JsError::new(&e))
}

/// `rhythm`.
fn rhythm_inner(cond_id: String) -> Result<String, String> {
    let cond_id = crate::js::from_json(&cond_id)?;
    let out = port::rhythm(cond_id)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "rhythm")]
pub fn rhythm(cond_id: String) -> Result<String, JsError> {
    rhythm_inner(cond_id).map_err(|e| JsError::new(&e))
}

/// `sampleSeries`.
fn sample_series_inner(cond_id: String, lead: String, times: String) -> Result<String, String> {
    let cond_id = crate::js::from_json(&cond_id)?;
    let lead = crate::js::from_json(&lead)?;
    let times = crate::js::from_json(&times)?;
    let out = port::sample_series(cond_id, lead, times)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "sampleSeries")]
pub fn sample_series(cond_id: String, lead: String, times: String) -> Result<String, JsError> {
    sample_series_inner(cond_id, lead, times).map_err(|e| JsError::new(&e))
}

/// `baselineSeries`.
fn baseline_series_inner(cond_id: String, lead: String, times: String) -> Result<String, String> {
    let cond_id = crate::js::from_json(&cond_id)?;
    let lead = crate::js::from_json(&lead)?;
    let times = crate::js::from_json(&times)?;
    let out = port::baseline_series(cond_id, lead, times)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "baselineSeries")]
pub fn baseline_series(cond_id: String, lead: String, times: String) -> Result<String, JsError> {
    baseline_series_inner(cond_id, lead, times).map_err(|e| JsError::new(&e))
}

// ---- the binary wire ------------------------------------------------------------------------

thread_local! {
    static WIRE_IN: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static WIRE_OUT: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// This module's memory, where `index.cjs` reads and writes the wire buffers.
#[wasm_bindgen(js_name = "rustAnythingWireMemory")]
pub fn rust_anything_wire_memory() -> JsValue {
    wasm_bindgen::memory()
}

/// The address of an argument buffer of `len` bytes.
#[wasm_bindgen(js_name = "rustAnythingWireIn")]
pub fn rust_anything_wire_in(len: u32) -> u32 {
    WIRE_IN.with(|b| {
        let mut b = b.borrow_mut();
        b.resize(len as usize, 0);
        b.as_mut_ptr() as usize as u32
    })
}

/// The address of the last result.
#[wasm_bindgen(js_name = "rustAnythingWireOut")]
pub fn rust_anything_wire_out() -> u32 {
    WIRE_OUT.with(|b| b.borrow().as_ptr() as usize as u32)
}

/// Reads `len` argument bytes, runs `f`, and keeps its result for `rustAnythingWireOut`.
fn wire_io(
    len: u32,
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> Result<u32, JsError> {
    let input = WIRE_IN.with(|b| std::mem::take(&mut *b.borrow_mut()));
    let mut w = wire::Writer::default();
    let result = f(
        &mut wire::Reader::new(&input[..(len as usize).min(input.len())]),
        &mut w,
    );
    WIRE_IN.with(|b| *b.borrow_mut() = input);
    match result {
        // A result of another shape than the TS type: JS runs the call through JSON.
        Err(e) if e.starts_with(wire::MISMATCH) => return Ok(u32::MAX),
        other => other.map_err(|e| JsError::new(&e))?,
    }
    let n = w.0.len();
    WIRE_OUT.with(|b| *b.borrow_mut() = w.0);
    Ok(u32::try_from(n).unwrap_or(u32::MAX))
}

/// `conditionIds` over the binary wire.
#[wasm_bindgen(js_name = "conditionIdsWire")]
pub fn condition_ids_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::condition_ids();
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

/// `leadIds` over the binary wire.
#[wasm_bindgen(js_name = "leadIdsWire")]
pub fn lead_ids_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::lead_ids();
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

static S_RNG_VALUES_0: wire::Schema = wire::Schema::Dyn;
static S_RNG_VALUES_1: wire::Schema = wire::Schema::Dyn;

/// `rngValues` over the binary wire.
#[wasm_bindgen(js_name = "rngValuesWire")]
pub fn rng_values_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let seed: Value = wire::read_value(r, &S_RNG_VALUES_0)?;
        let count: Value = wire::read_value(r, &S_RNG_VALUES_1)?;
        let out = &port::rng_values(seed, count);
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

static S_MORPHOLOGY_0: wire::Schema = wire::Schema::Dyn;

/// `morphology` over the binary wire.
#[wasm_bindgen(js_name = "morphologyWire")]
pub fn morphology_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let cond_id: Value = wire::read_value(r, &S_MORPHOLOGY_0)?;
        let out = &port::morphology(cond_id)?;
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

static S_RHYTHM_0: wire::Schema = wire::Schema::Dyn;

/// `rhythm` over the binary wire.
#[wasm_bindgen(js_name = "rhythmWire")]
pub fn rhythm_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let cond_id: Value = wire::read_value(r, &S_RHYTHM_0)?;
        let out = &port::rhythm(cond_id)?;
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

static S_SAMPLE_SERIES_0: wire::Schema = wire::Schema::Dyn;
static S_SAMPLE_SERIES_1: wire::Schema = wire::Schema::Dyn;
static S_SAMPLE_SERIES_2: wire::Schema = wire::Schema::Dyn;

/// `sampleSeries` over the binary wire.
#[wasm_bindgen(js_name = "sampleSeriesWire")]
pub fn sample_series_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let cond_id: Value = wire::read_value(r, &S_SAMPLE_SERIES_0)?;
        let lead: Value = wire::read_value(r, &S_SAMPLE_SERIES_1)?;
        let times: Value = wire::read_value(r, &S_SAMPLE_SERIES_2)?;
        let out = &port::sample_series(cond_id, lead, times)?;
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}

static S_BASELINE_SERIES_0: wire::Schema = wire::Schema::Dyn;
static S_BASELINE_SERIES_1: wire::Schema = wire::Schema::Dyn;
static S_BASELINE_SERIES_2: wire::Schema = wire::Schema::Dyn;

/// `baselineSeries` over the binary wire.
#[wasm_bindgen(js_name = "baselineSeriesWire")]
pub fn baseline_series_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let cond_id: Value = wire::read_value(r, &S_BASELINE_SERIES_0)?;
        let lead: Value = wire::read_value(r, &S_BASELINE_SERIES_1)?;
        let times: Value = wire::read_value(r, &S_BASELINE_SERIES_2)?;
        let out = &port::baseline_series(cond_id, lead, times)?;
        wire::write_dyn(w, &serde_json::to_value(out).map_err(|e| e.to_string())?);
        Ok(())
    })
}
