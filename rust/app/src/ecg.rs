//! The 12-lead monitor lab. Filled in by the ECG wave; the signature is the
//! contract the rest of the crate depends on.

use wasm_bindgen::JsValue;
use web_sys::{Document, Window};

pub fn start(window: &Window, document: &Document) -> Result<(), JsValue> {
    let _ = (window, document);
    Err(JsValue::from_str("ecg lab not implemented yet"))
}
