//! The heart-murmur phonocardiogram lab. Filled in by the murmur wave.

use wasm_bindgen::JsValue;
use web_sys::{Document, Window};

pub fn start(window: &Window, document: &Document) -> Result<(), JsValue> {
    let _ = (window, document);
    Err(JsValue::from_str("murmur lab not implemented yet"))
}
