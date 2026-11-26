//! DOM helpers — the small surface the two labs need.
//!
//! Each helper returns `Option`/`Result` instead of panicking: a lab running
//! against a page whose markup drifted should fail loudly in the console, not
//! abort the whole module.

use wasm_bindgen::prelude::Closure;
use wasm_bindgen::JsCast;
use web_sys::{Document, Element, HtmlCanvasElement, HtmlElement, Window};

/// `document.querySelector`, as an element.
pub fn qs(document: &Document, selector: &str) -> Option<Element> {
    document.query_selector(selector).ok().flatten()
}

/// Whether a selector matches, without cloning the element.
pub fn exists(document: &Document, selector: &str) -> bool {
    qs(document, selector).is_some()
}

/// `document.querySelectorAll`, in document order.
pub fn qsa(document: &Document, selector: &str) -> Vec<Element> {
    let list = match document.query_selector_all(selector) {
        Ok(list) => list,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::with_capacity(list.length() as usize);
    for index in 0..list.length() {
        if let Some(node) = list.item(index) {
            if let Ok(element) = node.dyn_into::<Element>() {
                out.push(element);
            }
        }
    }
    out
}

/// Sets `textContent`.
pub fn set_text(document: &Document, selector: &str, text: &str) {
    if let Some(element) = qs(document, selector) {
        element.set_text_content(Some(text));
    }
}

/// Sets `innerHTML` — used only where the original page injected markup built
/// from its own tables (readouts, info panels), never with user input.
pub fn set_html(document: &Document, selector: &str, html: &str) {
    if let Some(element) = qs(document, selector) {
        element.set_inner_html(html);
    }
}

/// Creates an element and appends it to `parent`.
pub fn append(document: &Document, parent: &Element, tag: &str, class: &str, text: &str) -> Option<Element> {
    let element = document.create_element(tag).ok()?;
    if !class.is_empty() {
        element.set_class_name(class);
    }
    if !text.is_empty() {
        element.set_text_content(Some(text));
    }
    parent.append_child(&element).ok()?;
    Some(element)
}

/// Adds a click listener that runs `handler` once per click.
pub fn on_click<F: FnMut() + 'static>(element: &Element, mut handler: F) {
    let callback = Closure::<dyn FnMut()>::new(move || handler());
    let _ = element.add_event_listener_with_callback("click", callback.as_ref().unchecked_ref());
    callback.forget();
}

/// The 2D context of a canvas, or `None` when the element is missing.
pub fn canvas_2d(document: &Document, selector: &str) -> Option<(HtmlCanvasElement, web_sys::CanvasRenderingContext2d)> {
    let element = qs(document, selector)?.dyn_into::<HtmlCanvasElement>().ok()?;
    let context = element.get_context("2d").ok().flatten()?.dyn_into::<web_sys::CanvasRenderingContext2d>().ok()?;
    Some((element, context))
}

/// `getComputedStyle(el).getPropertyValue(name)` on `:root`, trimmed — the page's
/// colour palette lives in CSS custom properties.
pub fn css_var(window: &Window, name: &str) -> String {
    let document = match window.document() {
        Some(document) => document,
        None => return String::new(),
    };
    let root = match document.document_element() {
        Some(root) => root,
        None => return String::new(),
    };
    let style = match window.get_computed_style(&root) {
        Ok(Some(style)) => style,
        _ => return String::new(),
    };
    style.get_property_value(name).unwrap_or_default().trim().to_string()
}

/// `window.devicePixelRatio`, clamped the way the original clamps it.
pub fn dpr(window: &Window) -> f64 {
    window.device_pixel_ratio().min(2.0).max(1.0)
}

/// `requestAnimationFrame` loop driven by `f(t_ms)`.
pub fn raf_loop<F: FnMut(f64) + 'static>(window: &Window, mut f: F) {
    let window = window.clone();
    let callback = Closure::<dyn FnMut(f64)>::new(move |timestamp: f64| f(timestamp));
    let _ = window.request_animation_frame(callback.as_ref().unchecked_ref());
    callback.forget();
}

/// Sets an attribute, ignoring a missing element.
pub fn set_attr(document: &Document, selector: &str, name: &str, value: &str) {
    if let Some(element) = qs(document, selector) {
        let _ = element.set_attribute(name, value);
    }
}

/// Toggles a class on every match of a selector.
pub fn toggle_class_all(document: &Document, selector: &str, class: &str, on: bool) {
    for element in qsa(document, selector) {
        let _ = element.class_list().toggle_with_force(class, on);
    }
}

/// Reads an input's numeric value, falling back to `default`.
pub fn input_number(document: &Document, selector: &str, default: f64) -> f64 {
    qs(document, selector)
        .and_then(|element| element.dyn_into::<web_sys::HtmlInputElement>().ok())
        .and_then(|input| input.value().parse::<f64>().ok())
        .filter(|value| value.is_finite())
        .unwrap_or(default)
}

/// Focuses the body, so keyboard handlers see the document rather than a chip.
pub fn blur_active(document: &Document) {
    if let Some(active) = document.active_element() {
        if let Ok(html) = active.dyn_into::<HtmlElement>() {
            let _ = html.blur();
        }
    }
}
