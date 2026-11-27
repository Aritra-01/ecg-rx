//! ECG RX — both labs, in Rust.
//!
//! The page decides which lab boots: `index.html` is the ECG monitor,
//! `heart-murmur-lab.html` the phonocardiogram. Everything else lives in
//! `ecg.rs` / `murmur.rs`; the numbers they draw come from the model crates.
//!
//! Nothing here reads state from JavaScript: the markup is a skeleton of ids,
//! the app fills it in.

mod audio;
mod conditions;
mod dom;
mod draw;
mod ecg;
mod model_api;
mod murmur;

use wasm_bindgen::prelude::*;

/// Boots the lab the page asks for. A page with neither marker boots nothing,
/// which is what a test harness or a stray page should get.
#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("no window"))?;
    let document = window.document().ok_or_else(|| JsValue::from_str("no document"))?;
    let path = window.location().pathname().unwrap_or_default();

    if path.contains("murmur") || dom::exists(&document, "#pcg") {
        murmur::start(&window, &document)?;
    } else if dom::exists(&document, "#monTrace") {
        ecg::start(&window, &document)?;
    }
    Ok(())
}
