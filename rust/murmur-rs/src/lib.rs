//! JS bindings for `model/murmur-core.mjs`: generated from the signatures in `port.rs` by rust-anything.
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
    let out = port::condition_ids()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "conditionIds")]
pub fn condition_ids() -> Result<String, JsError> {
    condition_ids_inner().map_err(|e| JsError::new(&e))
}

/// `maneuverIds`.
fn maneuver_ids_inner() -> Result<String, String> {
    let out = port::maneuver_ids()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "maneuverIds")]
pub fn maneuver_ids() -> Result<String, JsError> {
    maneuver_ids_inner().map_err(|e| JsError::new(&e))
}

/// `siteIds`.
fn site_ids_inner() -> Result<String, String> {
    let out = port::site_ids()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "siteIds")]
pub fn site_ids() -> Result<String, JsError> {
    site_ids_inner().map_err(|e| JsError::new(&e))
}

/// `valveIds`.
fn valve_ids_inner() -> Result<String, String> {
    let out = port::valve_ids()?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "valveIds")]
pub fn valve_ids() -> Result<String, JsError> {
    valve_ids_inner().map_err(|e| JsError::new(&e))
}

/// `config`.
fn config_inner(cond_id: String, man_id: String, site_id: String) -> Result<String, String> {
    let cond_id = crate::js::from_json(&cond_id)?;
    let man_id = crate::js::from_json(&man_id)?;
    let site_id = crate::js::from_json(&site_id)?;
    let out = port::config(cond_id, man_id, site_id)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "config")]
pub fn config(cond_id: String, man_id: String, site_id: String) -> Result<String, JsError> {
    config_inner(cond_id, man_id, site_id).map_err(|e| JsError::new(&e))
}

/// `phase`.
fn phase_inner(t: String, hr: String, speed: String) -> Result<String, String> {
    let t = crate::js::from_json(&t)?;
    let hr = crate::js::from_json(&hr)?;
    let speed = crate::js::from_json(&speed)?;
    let out = port::phase(t, hr, speed)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "phase")]
pub fn phase(t: String, hr: String, speed: String) -> Result<String, JsError> {
    phase_inner(t, hr, speed).map_err(|e| JsError::new(&e))
}

/// `frame`.
fn frame_inner(
    cond_id: String,
    man_id: String,
    site_id: String,
    p: String,
) -> Result<String, String> {
    let cond_id = crate::js::from_json(&cond_id)?;
    let man_id = crate::js::from_json(&man_id)?;
    let site_id = crate::js::from_json(&site_id)?;
    let p = crate::js::from_json(&p)?;
    let out = port::frame(cond_id, man_id, site_id, p)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "frame")]
pub fn frame(
    cond_id: String,
    man_id: String,
    site_id: String,
    p: String,
) -> Result<String, JsError> {
    frame_inner(cond_id, man_id, site_id, p).map_err(|e| JsError::new(&e))
}

/// `state`.
fn state_inner(
    cond_id: String,
    man_id: String,
    site_id: String,
    t: String,
    hr: String,
    speed: String,
) -> Result<String, String> {
    let cond_id = crate::js::from_json(&cond_id)?;
    let man_id = crate::js::from_json(&man_id)?;
    let site_id = crate::js::from_json(&site_id)?;
    let t = crate::js::from_json(&t)?;
    let hr = crate::js::from_json(&hr)?;
    let speed = crate::js::from_json(&speed)?;
    let out = port::state(cond_id, man_id, site_id, t, hr, speed)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "state")]
pub fn state(
    cond_id: String,
    man_id: String,
    site_id: String,
    t: String,
    hr: String,
    speed: String,
) -> Result<String, JsError> {
    state_inner(cond_id, man_id, site_id, t, hr, speed).map_err(|e| JsError::new(&e))
}

/// `envelopeSeries`.
fn envelope_series_inner(
    cond_id: String,
    man_id: String,
    site_id: String,
    t0: String,
    t1: String,
    step: String,
    hr: String,
    speed: String,
) -> Result<String, String> {
    let cond_id = crate::js::from_json(&cond_id)?;
    let man_id = crate::js::from_json(&man_id)?;
    let site_id = crate::js::from_json(&site_id)?;
    let t0 = crate::js::from_json(&t0)?;
    let t1 = crate::js::from_json(&t1)?;
    let step = crate::js::from_json(&step)?;
    let hr = crate::js::from_json(&hr)?;
    let speed = crate::js::from_json(&speed)?;
    let out = port::envelope_series(cond_id, man_id, site_id, t0, t1, step, hr, speed)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "envelopeSeries")]
pub fn envelope_series(
    cond_id: String,
    man_id: String,
    site_id: String,
    t0: String,
    t1: String,
    step: String,
    hr: String,
    speed: String,
) -> Result<String, JsError> {
    envelope_series_inner(cond_id, man_id, site_id, t0, t1, step, hr, speed)
        .map_err(|e| JsError::new(&e))
}

/// `schedule`.
fn schedule_inner(
    cond_id: String,
    man_id: String,
    site_id: String,
    start: String,
    hr: String,
    speed: String,
    mvol: String,
    sample_rate: String,
) -> Result<String, String> {
    let cond_id = crate::js::from_json(&cond_id)?;
    let man_id = crate::js::from_json(&man_id)?;
    let site_id = crate::js::from_json(&site_id)?;
    let start = crate::js::from_json(&start)?;
    let hr = crate::js::from_json(&hr)?;
    let speed = crate::js::from_json(&speed)?;
    let mvol = crate::js::from_json(&mvol)?;
    let sample_rate = crate::js::from_json(&sample_rate)?;
    let out = port::schedule(
        cond_id,
        man_id,
        site_id,
        start,
        hr,
        speed,
        mvol,
        sample_rate,
    )?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "schedule")]
pub fn schedule(
    cond_id: String,
    man_id: String,
    site_id: String,
    start: String,
    hr: String,
    speed: String,
    mvol: String,
    sample_rate: String,
) -> Result<String, JsError> {
    schedule_inner(
        cond_id,
        man_id,
        site_id,
        start,
        hr,
        speed,
        mvol,
        sample_rate,
    )
    .map_err(|e| JsError::new(&e))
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

static S_CONDITION_IDS_OUT: wire::Schema = wire::Schema::Dyn;

/// `conditionIds` over the binary wire.
#[wasm_bindgen(js_name = "conditionIdsWire")]
pub fn condition_ids_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::condition_ids()?;
        wire::write_value(w, out, &S_CONDITION_IDS_OUT)?;
        Ok(())
    })
}

static S_MANEUVER_IDS_OUT: wire::Schema = wire::Schema::Dyn;

/// `maneuverIds` over the binary wire.
#[wasm_bindgen(js_name = "maneuverIdsWire")]
pub fn maneuver_ids_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::maneuver_ids()?;
        wire::write_value(w, out, &S_MANEUVER_IDS_OUT)?;
        Ok(())
    })
}

static S_SITE_IDS_OUT: wire::Schema = wire::Schema::Dyn;

/// `siteIds` over the binary wire.
#[wasm_bindgen(js_name = "siteIdsWire")]
pub fn site_ids_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::site_ids()?;
        wire::write_value(w, out, &S_SITE_IDS_OUT)?;
        Ok(())
    })
}

static S_VALVE_IDS_OUT: wire::Schema = wire::Schema::Dyn;

/// `valveIds` over the binary wire.
#[wasm_bindgen(js_name = "valveIdsWire")]
pub fn valve_ids_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |_r, w| {
        let out = &port::valve_ids()?;
        wire::write_value(w, out, &S_VALVE_IDS_OUT)?;
        Ok(())
    })
}

static S_CONFIG_0: wire::Schema = wire::Schema::Dyn;
static S_CONFIG_1: wire::Schema = wire::Schema::Dyn;
static S_CONFIG_2: wire::Schema = wire::Schema::Dyn;
static S_CONFIG_OUT: wire::Schema = wire::Schema::Dyn;

/// `config` over the binary wire.
#[wasm_bindgen(js_name = "configWire")]
pub fn config_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let cond_id: serde_json::Value = wire::read_value(r, &S_CONFIG_0)?;
        let man_id: serde_json::Value = wire::read_value(r, &S_CONFIG_1)?;
        let site_id: serde_json::Value = wire::read_value(r, &S_CONFIG_2)?;
        let out = &port::config(cond_id, man_id, site_id)?;
        wire::write_value(w, out, &S_CONFIG_OUT)?;
        Ok(())
    })
}

static S_PHASE_0: wire::Schema = wire::Schema::Dyn;
static S_PHASE_1: wire::Schema = wire::Schema::Dyn;
static S_PHASE_2: wire::Schema = wire::Schema::Dyn;
static S_PHASE_OUT: wire::Schema = wire::Schema::Dyn;

/// `phase` over the binary wire.
#[wasm_bindgen(js_name = "phaseWire")]
pub fn phase_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let t: serde_json::Value = wire::read_value(r, &S_PHASE_0)?;
        let hr: serde_json::Value = wire::read_value(r, &S_PHASE_1)?;
        let speed: serde_json::Value = wire::read_value(r, &S_PHASE_2)?;
        let out = &port::phase(t, hr, speed)?;
        wire::write_value(w, out, &S_PHASE_OUT)?;
        Ok(())
    })
}

static S_FRAME_0: wire::Schema = wire::Schema::Dyn;
static S_FRAME_1: wire::Schema = wire::Schema::Dyn;
static S_FRAME_2: wire::Schema = wire::Schema::Dyn;
static S_FRAME_3: wire::Schema = wire::Schema::Dyn;
static S_FRAME_OUT: wire::Schema = wire::Schema::Dyn;

/// `frame` over the binary wire.
#[wasm_bindgen(js_name = "frameWire")]
pub fn frame_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let cond_id: serde_json::Value = wire::read_value(r, &S_FRAME_0)?;
        let man_id: serde_json::Value = wire::read_value(r, &S_FRAME_1)?;
        let site_id: serde_json::Value = wire::read_value(r, &S_FRAME_2)?;
        let p: serde_json::Value = wire::read_value(r, &S_FRAME_3)?;
        let out = &port::frame(cond_id, man_id, site_id, p)?;
        wire::write_value(w, out, &S_FRAME_OUT)?;
        Ok(())
    })
}

static S_STATE_0: wire::Schema = wire::Schema::Dyn;
static S_STATE_1: wire::Schema = wire::Schema::Dyn;
static S_STATE_2: wire::Schema = wire::Schema::Dyn;
static S_STATE_3: wire::Schema = wire::Schema::Dyn;
static S_STATE_4: wire::Schema = wire::Schema::Dyn;
static S_STATE_5: wire::Schema = wire::Schema::Dyn;
static S_STATE_OUT: wire::Schema = wire::Schema::Dyn;

/// `state` over the binary wire.
#[wasm_bindgen(js_name = "stateWire")]
pub fn state_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let cond_id: serde_json::Value = wire::read_value(r, &S_STATE_0)?;
        let man_id: serde_json::Value = wire::read_value(r, &S_STATE_1)?;
        let site_id: serde_json::Value = wire::read_value(r, &S_STATE_2)?;
        let t: serde_json::Value = wire::read_value(r, &S_STATE_3)?;
        let hr: serde_json::Value = wire::read_value(r, &S_STATE_4)?;
        let speed: serde_json::Value = wire::read_value(r, &S_STATE_5)?;
        let out = &port::state(cond_id, man_id, site_id, t, hr, speed)?;
        wire::write_value(w, out, &S_STATE_OUT)?;
        Ok(())
    })
}

static S_ENVELOPE_SERIES_0: wire::Schema = wire::Schema::Dyn;
static S_ENVELOPE_SERIES_1: wire::Schema = wire::Schema::Dyn;
static S_ENVELOPE_SERIES_2: wire::Schema = wire::Schema::Dyn;
static S_ENVELOPE_SERIES_3: wire::Schema = wire::Schema::Dyn;
static S_ENVELOPE_SERIES_4: wire::Schema = wire::Schema::Dyn;
static S_ENVELOPE_SERIES_5: wire::Schema = wire::Schema::Dyn;
static S_ENVELOPE_SERIES_6: wire::Schema = wire::Schema::Dyn;
static S_ENVELOPE_SERIES_7: wire::Schema = wire::Schema::Dyn;
static S_ENVELOPE_SERIES_OUT: wire::Schema = wire::Schema::Dyn;

/// `envelopeSeries` over the binary wire.
#[wasm_bindgen(js_name = "envelopeSeriesWire")]
pub fn envelope_series_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let cond_id: serde_json::Value = wire::read_value(r, &S_ENVELOPE_SERIES_0)?;
        let man_id: serde_json::Value = wire::read_value(r, &S_ENVELOPE_SERIES_1)?;
        let site_id: serde_json::Value = wire::read_value(r, &S_ENVELOPE_SERIES_2)?;
        let t0: serde_json::Value = wire::read_value(r, &S_ENVELOPE_SERIES_3)?;
        let t1: serde_json::Value = wire::read_value(r, &S_ENVELOPE_SERIES_4)?;
        let step: serde_json::Value = wire::read_value(r, &S_ENVELOPE_SERIES_5)?;
        let hr: serde_json::Value = wire::read_value(r, &S_ENVELOPE_SERIES_6)?;
        let speed: serde_json::Value = wire::read_value(r, &S_ENVELOPE_SERIES_7)?;
        let out = &port::envelope_series(cond_id, man_id, site_id, t0, t1, step, hr, speed)?;
        wire::write_value(w, out, &S_ENVELOPE_SERIES_OUT)?;
        Ok(())
    })
}

static S_SCHEDULE_0: wire::Schema = wire::Schema::Dyn;
static S_SCHEDULE_1: wire::Schema = wire::Schema::Dyn;
static S_SCHEDULE_2: wire::Schema = wire::Schema::Dyn;
static S_SCHEDULE_3: wire::Schema = wire::Schema::Dyn;
static S_SCHEDULE_4: wire::Schema = wire::Schema::Dyn;
static S_SCHEDULE_5: wire::Schema = wire::Schema::Dyn;
static S_SCHEDULE_6: wire::Schema = wire::Schema::Dyn;
static S_SCHEDULE_7: wire::Schema = wire::Schema::Dyn;
static S_SCHEDULE_OUT: wire::Schema = wire::Schema::Dyn;

/// `schedule` over the binary wire.
#[wasm_bindgen(js_name = "scheduleWire")]
pub fn schedule_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let cond_id: serde_json::Value = wire::read_value(r, &S_SCHEDULE_0)?;
        let man_id: serde_json::Value = wire::read_value(r, &S_SCHEDULE_1)?;
        let site_id: serde_json::Value = wire::read_value(r, &S_SCHEDULE_2)?;
        let start: serde_json::Value = wire::read_value(r, &S_SCHEDULE_3)?;
        let hr: serde_json::Value = wire::read_value(r, &S_SCHEDULE_4)?;
        let speed: serde_json::Value = wire::read_value(r, &S_SCHEDULE_5)?;
        let mvol: serde_json::Value = wire::read_value(r, &S_SCHEDULE_6)?;
        let sample_rate: serde_json::Value = wire::read_value(r, &S_SCHEDULE_7)?;
        let out = &port::schedule(
            cond_id,
            man_id,
            site_id,
            start,
            hr,
            speed,
            mvol,
            sample_rate,
        )?;
        wire::write_value(w, out, &S_SCHEDULE_OUT)?;
        Ok(())
    })
}
