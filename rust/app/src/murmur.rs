//! The heart-murmur phonocardiogram lab.
//!
//! The acoustics live in the ported model (`murmur-core`, gate-green against 4111
//! recorded cases). This file is the instrument around it: the PCG trace on its
//! paper, the phase caption, the valve and jet states, and the controls.
//!
//! Deliberate gap, recorded in `rust/MAP.md`: the sound itself. The model already
//! returns the schedule, but wiring it to an `AudioContext` is not ported yet, so
//! the page is silent and says so in the caption.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::prelude::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use web_sys::{Document, Window};

use crate::dom;
use crate::draw;
use crate::model_api;

const PCG_H: f64 = 160.0;

struct Lab {
    window: Window,
    document: Document,
    condition: String,
    maneuver: String,
    site: String,
    playing: bool,
    hr: f64,
    volume: f64,
    clock: f64,
    last_frame: f64,
}

pub fn start(window: &Window, document: &Document) -> Result<(), JsValue> {
    let condition = first_of(murmur_core::port::condition_ids(), "normal");
    let maneuver = first_of(murmur_core::port::maneuver_ids(), "none");
    let site = first_of(murmur_core::port::site_ids(), "A");
    let hr = dom::input_number(document, "#hr", 72.0).clamp(40.0, 180.0);

    let state = Rc::new(RefCell::new(Lab {
        window: window.clone(),
        document: document.clone(),
        condition,
        maneuver,
        site,
        playing: true,
        hr,
        volume: dom::input_number(document, "#vol", 0.6) / 100.0,
        clock: 0.0,
        last_frame: window.performance().map(|p| p.now()).unwrap_or(0.0),
    }));

    wire_controls(&state);
    {
        let mut lab = state.borrow_mut();
        lab.paint(false);
    }
    animate(&state);
    Ok(())
}

/// The id lists come back as `Result<Value, String>` from the port; take the first
/// string, or `fallback` when the model refuses.
fn first_of(value: Result<serde_json::Value, String>, fallback: &str) -> String {
    value
        .ok()
        .as_ref()
        .and_then(|value| value.as_array())
        .and_then(|items| items.first())
        .and_then(|item| item.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| fallback.to_string())
}

fn animate(state: &Rc<RefCell<Lab>>) {
    let next = Rc::clone(state);
    let handle = Closure::<dyn FnMut(f64)>::new(move |now: f64| {
        next.borrow_mut().tick(now);
        animate(&next);
    });
    let window = state.borrow().window.clone();
    let _ = window.request_animation_frame(handle.as_ref().unchecked_ref());
    handle.forget();
}

fn wire_controls(state: &Rc<RefCell<Lab>>) {
    let document = state.borrow().document.clone();
    if let Some(button) = dom::qs(&document, "#play") {
        let state = Rc::clone(state);
        let handle = button.clone();
        dom::on_click(&button, move || {
            let mut lab = state.borrow_mut();
            lab.playing = !lab.playing;
            let label = if lab.playing { "Pause" } else { "Play" };
            dom::set_text(&lab.document, "#playLabel", label);
            let _ = handle.set_attribute("aria-pressed", if lab.playing { "true" } else { "false" });
        });
    }
    for (selector, field) in [("#hr", "hr"), ("#vol", "vol")] {
        let Some(slider) = dom::qs(&document, selector) else {
            continue;
        };
        let state = Rc::clone(state);
        let selector = selector.to_string();
        let field = field.to_string();
        let callback = Closure::<dyn FnMut(web_sys::Event)>::new(move |_event: web_sys::Event| {
            let document = state.borrow().document.clone();
            let value = dom::input_number(&document, &selector, 60.0);
            let mut lab = state.borrow_mut();
            match field.as_str() {
                "hr" => lab.hr = value.clamp(40.0, 180.0),
                _ => lab.volume = (value / 100.0).clamp(0.0, 1.0),
            }
        });
        let _ = slider.add_event_listener_with_callback("input", callback.as_ref().unchecked_ref());
        callback.forget();
    }
}

impl Lab {
    fn tick(&mut self, now: f64) {
        let dt = ((now - self.last_frame) / 1000.0).clamp(0.0, 0.1);
        self.last_frame = now;
        if self.playing {
            self.clock += dt;
        }
        self.paint(true);
    }

    /// Draws the trace and pushes the model's state onto the page. `animated`
    /// only controls whether the playhead advances between paints.
    fn paint(&mut self, animated: bool) {
        let cycle = 60.0 / self.hr;
        let sys = self
            .state()
            .map(|state| state.sys)
            .filter(|sys| *sys > 0.0)
            .unwrap_or(cycle * 0.35);

        // --- the PCG trace over one cycle
        let Some((canvas, _)) = dom::canvas_2d(&self.document, "#pcg") else {
            return;
        };
        let width = dom::qs(&self.document, "#pcg")
            .map(|element| element.client_width() as f64)
            .filter(|width| *width > 0.0)
            .unwrap_or(720.0);
        let Some(context) = draw::setup_canvas(&canvas, width, PCG_H, dom::dpr(&self.window)) else {
            return;
        };
        context.set_fill_style_str(&dom::css_var(&self.window, "--paper"));
        context.fill_rect(0.0, 0.0, width, PCG_H);

        // paper: 40 ms columns, five rows either side of the midline
        let mid = PCG_H / 2.0;
        let amplitude = PCG_H * 0.42;
        context.set_line_width(1.0);
        let mut t = -0.06;
        while t < cycle - 0.06 {
            let major = ((t / 0.04).round() as i64) % 5 == 0;
            context.set_stroke_style_str(&dom::css_var(&self.window, if major { "--grid2" } else { "--grid1" }));
            let x = ((t + 0.06) / cycle) * width;
            context.begin_path();
            context.move_to(x.round() + 0.5, 0.0);
            context.line_to(x.round() + 0.5, PCG_H);
            context.stroke();
            t += 0.04;
        }
        for k in -5..=5 {
            let y = (mid + k as f64 * amplitude / 5.0).round() + 0.5;
            context.set_stroke_style_str(&dom::css_var(&self.window, if k % 5 == 0 { "--grid2" } else { "--grid1" }));
            context.begin_path();
            context.move_to(0.0, y);
            context.line_to(width, y);
            context.stroke();
        }

        // systole / diastole band along the bottom
        let band_y = PCG_H - 18.0;
        context.set_fill_style_str(&dom::css_var(&self.window, "--accent"));
        context.set_global_alpha(0.85);
        context.fill_rect(0.0, band_y, (sys / cycle) * width, 4.0);
        context.set_global_alpha(1.0);

        // the murmur envelopes, each scaled by its gain
        if let Some(sweep) = model_api::murmur_sweep(
            &self.condition,
            &self.maneuver,
            &self.site,
            -0.06,
            cycle - 0.06,
            0.002,
            self.hr,
            1.0,
        ) {
            context.set_stroke_style_str(&dom::css_var(&self.window, "--trace"));
            context.set_line_width(1.6);
            let points = sweep.samples.first().map(|channel| channel.len()).unwrap_or(0);
            for (channel_index, channel) in sweep.samples.iter().enumerate() {
                let gain = sweep.gains.get(channel_index).copied().unwrap_or(1.0);
                context.begin_path();
                for (index, value) in channel.iter().enumerate() {
                    let x = (index as f64 / points.max(1) as f64) * width;
                    let y = mid - value * gain * amplitude;
                    if index == 0 {
                        context.move_to(x, y);
                    } else {
                        context.line_to(x, y);
                    }
                }
                context.stroke();
            }

            // playhead
            if animated {
                let phase = ((self.clock % cycle) / cycle).clamp(0.0, 1.0);
                let x = phase * width;
                context.set_stroke_style_str(&dom::css_var(&self.window, "--accent"));
                context.set_line_width(2.0);
                context.begin_path();
                context.move_to(x, 0.0);
                context.line_to(x, PCG_H);
                context.stroke();
            }
        }

        // --- captions and the valve/jet states
        if let Some(state) = self.state() {
            dom::set_text(&self.document, "#phaseName", &state.phase);
            dom::set_text(&self.document, "#phaseText", &state.phase_text);
            for valve in &state.valves {
                let selector = format!("#valve-{}", valve.id);
                if dom::exists(&self.document, &selector) {
                    dom::toggle_class_all(&self.document, &selector, "open", valve.state == "open");
                }
            }
            for jet in &state.jets {
                if let Some(element) = dom::qs(&self.document, &format!("[data-jet=\"{}\"]", jet.d)) {
                    set_opacity(&element, jet.opacity);
                }
            }
        }
    }

    fn state(&self) -> Option<model_api::MurmurState> {
        model_api::murmur_state(&self.condition, &self.maneuver, &self.site, self.clock % (60.0 / self.hr), self.hr, 1.0)
    }
}

fn set_opacity(element: &web_sys::Element, opacity: f64) {
    if let Some(html) = element.dyn_ref::<web_sys::HtmlElement>() {
        let _ = html.style().set_property("opacity", &format!("{opacity:.3}"));
    }
}
