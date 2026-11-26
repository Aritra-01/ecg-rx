//! The lab's state: which condition, which lead, when the heart is and how the
//! monitor is laid out.
//!
//! Nothing here computes a waveform. Every number the page shows comes from
//! `model_api`; this module only keeps the page's own settings and applies a
//! condition or a lead change to the DOM.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use wasm_bindgen::JsValue;
use web_sys::{CanvasRenderingContext2d, Document, HtmlCanvasElement, HtmlElement, Window};

use crate::conditions::{self, Condition};
use crate::dom;
use crate::draw;
use crate::ecg::audio;
use crate::ecg::shape::{self, Rhythm, Shapes};
use crate::model_api;

/// The monitor's geometry and the sweep's cursor — the page's own `mon` object.
pub struct Mon {
    pub w: f64,
    pub h: f64,
    pub pxmm: f64,
    pub win: f64,
    pub last_t: f64,
    pub px: Option<f64>,
    pub py: f64,
    pub mid: f64,
}

impl Mon {
    fn new() -> Mon {
        Mon {
            w: 0.0,
            h: 200.0,
            pxmm: 4.0,
            win: 5.0,
            last_t: 0.0,
            px: None,
            py: 0.0,
            mid: 110.0,
        }
    }
}

/// Everything the ECG lab needs between frames.
pub struct App {
    pub window: Window,
    pub document: Document,
    pub dpr: f64,
    pub cond: &'static Condition,
    pub lead: &'static str,
    pub speed: f64,
    pub playing: bool,
    pub beep: bool,
    pub sim_t: f64,
    pub last_frame: f64,
    pub mon: Mon,
    pub rhythm: Rhythm,
    pub shapes: Shapes,
    pub trace_cv: HtmlCanvasElement,
    pub trace_ctx: CanvasRenderingContext2d,
    pub audio: Option<web_sys::AudioContext>,
    pub tour: Option<i32>,
    pub tour_index: usize,
    pub me: Option<Weak<RefCell<App>>>,
}

/// The page's rhythm length: the model runs a 240 s loop and the page restarts
/// one second before the end, so a wrapped sweep never draws a seam.
pub const LOOP: f64 = 240.0;

impl App {
    /// Builds the state from the live page, or `None` when the markup is missing.
    pub fn new(window: &Window, document: &Document) -> Option<App> {
        let (trace_cv, trace_ctx) = dom::canvas_2d(document, "#monTrace")?;
        let cond = conditions::get("normal")?;
        let last_frame = window.performance().map(|p| p.now()).unwrap_or(0.0);
        Some(App {
            window: window.clone(),
            document: document.clone(),
            dpr: dom::dpr(window),
            cond,
            lead: cond.lead,
            speed: 1.0,
            playing: true,
            beep: false,
            sim_t: 0.0,
            last_frame,
            mon: Mon::new(),
            rhythm: shape::rhythm(cond.id),
            shapes: shape::shapes(cond.id),
            trace_cv,
            trace_ctx,
            audio: None,
            tour: None,
            tour_index: 0,
            me: None,
        })
    }

    /// One animation frame: advance the heart, sweep the trace, light the
    /// conduction system.
    pub fn frame(&mut self, now: f64) {
        let mut dt = (now - self.last_frame) / 1000.0;
        if !dt.is_finite() || dt < 0.0 {
            dt = 0.0;
        }
        self.last_frame = now;
        let dt = dt.min(0.1);
        if self.playing {
            let previous = self.sim_t;
            self.sim_t += dt * self.speed;
            if self.beep {
                let mut index = self.rhythm.ventricular_from(previous);
                while index < self.rhythm.ventricular.len() && self.rhythm.ventricular[index].t0 < self.sim_t {
                    audio::beep(&self.audio);
                    index += 1;
                }
            }
            if self.sim_t >= LOOP - 1.0 {
                self.sim_t = 0.0;
                self.mon.last_t = 0.0;
            }
            self.draw_mon();
        }
        self.update_diag(self.sim_t);
    }

    /// The page's `setCond`: rebind the model, repaint every panel.
    pub fn set_cond(&mut self, id: &str) {
        let cond = match conditions::get(id) {
            Some(cond) => cond,
            None => return,
        };
        self.cond = cond;
        for chip in dom::qsa(&self.document, ".chip") {
            let pressed = chip.get_attribute("data-id").as_deref() == Some(id);
            let _ = chip.set_attribute("aria-pressed", if pressed { "true" } else { "false" });
        }
        self.rhythm = shape::rhythm(cond.id);
        self.shapes = shape::shapes(cond.id);

        dom::set_text(&self.document, "#monTitle", cond.name);
        dom::set_html(&self.document, "#readout", &readout_html(cond));
        dom::set_html(&self.document, "#info", &info_html(cond));

        self.setup_diag();
        self.reset_mon();
        self.set_lead(cond.lead);
        self.draw12();
    }

    /// The page's `selectCond`: a user-facing condition change, with the hash,
    /// the header rate and the tour all following it.
    pub fn select_cond(&mut self, id: &str) {
        self.set_cond(id);
        self.sync_bpm();
        self.stop_tour();
        self.set_hash(self.cond.id);
        self.flash_monitor();
    }

    /// The page's `setLead`.
    pub fn set_lead(&mut self, lead: &'static str) {
        self.lead = lead;
        for button in dom::qsa(&self.document, "#leads button") {
            let pressed = button.get_attribute("data-l").as_deref() == Some(lead);
            let _ = button.set_attribute("aria-pressed", if pressed { "true" } else { "false" });
        }
        dom::set_text(&self.document, "#monLead", lead);
        draw::clear(&self.trace_cv, &self.trace_ctx);
        self.mon.px = None;
        self.mon.last_t = (self.sim_t - self.mon.win * 0.98).max(0.0);
        self.draw_mon();
        self.draw_beat();
    }

    /// The page's `resetMon`.
    pub fn reset_mon(&mut self) {
        draw::clear(&self.trace_cv, &self.trace_ctx);
        self.sim_t = 0.0;
        self.mon.last_t = 0.0;
        self.mon.px = None;
    }

    /// Pause / play, with the button's own labels.
    pub fn toggle_play(&mut self) {
        self.playing = !self.playing;
        let pressed = if self.playing { "true" } else { "false" };
        dom::set_attr(&self.document, "#play", "aria-pressed", pressed);
        dom::set_text(&self.document, "#playLabel", if self.playing { "Pause" } else { "Play" });
        dom::set_html(
            &self.document,
            "#playIcon",
            if self.playing {
                "<path fill=\"currentColor\" d=\"M6 4h4v16H6zM14 4h4v16h-4z\"/>"
            } else {
                "<path fill=\"currentColor\" d=\"M7 4.5v15l12-7.5z\"/>"
            },
        );
    }

    /// The beep toggle. The audio context is created on the first click only, so
    /// a page that never beeps never asks the browser for sound.
    pub fn toggle_beep(&mut self) {
        if self.audio.is_none() {
            self.audio = web_sys::AudioContext::new().ok();
        }
        if let Some(context) = &self.audio {
            if context.state() != web_sys::AudioContextState::Running {
                let _ = context.resume();
            }
        }
        self.beep = !self.beep;
        let pressed = if self.beep { "true" } else { "false" };
        dom::set_attr(&self.document, "#beep", "aria-pressed", pressed);
        dom::set_text(&self.document, "#beep", if self.beep { "Beep on" } else { "Beep off" });
    }

    /// The header's rate badge and its beating dot — the page's `syncBpm`.
    pub fn sync_bpm(&mut self) {
        let rate = rate_of(self.cond);
        let text = if self.cond.rhythm_type == "vf" || self.cond.rhythm_type == "asys" {
            "\u{2014}".to_string()
        } else {
            rate.to_string()
        };
        dom::set_text(&self.document, "#rxBpm", &text);
        if let Some(dot) = dom::qs(&self.document, ".rx-live i") {
            if let Ok(dot) = dot.dyn_into::<HtmlElement>() {
                let seconds = (60.0 / rate.max(18.0).min(230.0)).max(0.34);
                let _ = dot.style().set_property("animation-duration", &format!("{seconds}s"));
            }
        }
    }

    /// Writes the condition into the address bar, the way the page shares links.
    pub fn set_hash(&self, id: &str) {
        if let Ok(history) = self.window.history() {
            let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&format!("#{id}")));
        }
    }

    /// Restarts the monitor panel's flash animation.
    pub fn flash_monitor(&self) {
        let panel = match dom::qs(&self.document, ".mon") {
            Some(panel) => panel,
            None => return,
        };
        let _ = panel.class_list().remove_1("rx-flash");
        if let Ok(html) = panel.clone().dyn_into::<HtmlElement>() {
            let _ = html.offset_width();
        }
        let _ = panel.class_list().add_1("rx-flash");
    }

    /// Clicks one of the page's own buttons, so the handler stays in one place.
    pub fn click(&self, selector: &str) {
        if let Some(element) = dom::qs(&self.document, selector) {
            if let Ok(html) = element.dyn_into::<HtmlElement>() {
                html.click();
            }
        }
    }

    /// Clicks the nth lead button.
    pub fn click_lead(&self, index: usize) {
        if let Some(button) = dom::qsa(&self.document, "#leads button").get(index) {
            if let Ok(html) = button.clone().dyn_into::<HtmlElement>() {
                html.click();
            }
        }
    }

    /// The auto-tour, advanced one condition per tick.
    pub fn tour_step(&mut self) {
        let ids = conditions::CONDITIONS;
        if ids.is_empty() {
            return;
        }
        self.tour_index = (self.tour_index + 1) % ids.len();
        let id = ids[self.tour_index].id;
        self.set_cond(id);
        self.sync_bpm();
        self.flash_monitor();
    }

    /// Starts the auto-tour; the callback is owned by the browser from here on.
    pub fn start_tour(&mut self) {
        let weak = match &self.me {
            Some(weak) => weak.clone(),
            None => return,
        };
        let window = self.window.clone();
        let callback = wasm_bindgen::prelude::Closure::<dyn FnMut()>::new(move || {
            if let Some(app) = weak.upgrade() {
                if let Ok(mut app) = app.try_borrow_mut() {
                    app.tour_step();
                }
            }
        });
        match window.set_interval_with_callback_and_timeout_and_arguments_0(callback.as_ref().unchecked_ref(), 5200) {
            Ok(handle) => {
                callback.forget();
                self.tour = Some(handle);
                dom::set_attr(&self.document, "#rxTour", "aria-pressed", "true");
                dom::set_text(&self.document, "#rxTour", "Stop tour");
            }
            Err(_) => callback.forget(),
        }
    }

    /// Stops the auto-tour, if one is running.
    pub fn stop_tour(&mut self) {
        if let Some(handle) = self.tour.take() {
            self.window.clear_interval_with_handle(handle);
        }
        dom::set_attr(&self.document, "#rxTour", "aria-pressed", "false");
        dom::set_text(&self.document, "#rxTour", "Auto-tour");
    }

    /// Toggles the auto-tour from the header button.
    pub fn toggle_tour(&mut self) {
        if self.tour.is_some() {
            self.stop_tour();
        } else {
            self.tour_index = conditions::CONDITIONS
                .iter()
                .position(|condition| condition.id == self.cond.id)
                .unwrap_or(0);
            self.start_tour();
        }
    }
}

/// Borrows the shared app for one UI callback. A callback that fires while a
/// frame already holds the borrow is dropped rather than panicking.
pub fn with_app<F: FnOnce(&mut App)>(app: &Rc<RefCell<App>>, f: F) {
    if let Ok(mut app) = app.try_borrow_mut() {
        f(&mut app);
    }
}

/// The page's `rateOf`: the model's declared rate, else the first number the
/// readout prints.
pub fn rate_of(cond: &Condition) -> f64 {
    if let Some(rate) = cond.rate {
        return rate;
    }
    if let Some(atrial) = cond.atrial {
        return atrial;
    }
    let first = cond.read.first().copied().unwrap_or("");
    let trimmed = first.trim_start();
    let after_tilde = trimmed.strip_prefix('~').unwrap_or(trimmed);
    let digits: String = after_tilde.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<f64>().unwrap_or(72.0)
}

/// The readout cell labels, in the page's order.
const READ_LABELS: [&str; 5] = ["Rate (bpm)", "Rhythm", "PR", "QRS", "QTc"];

fn readout_html(cond: &Condition) -> String {
    let mut html = String::new();
    for (index, value) in cond.read.iter().enumerate() {
        let label = READ_LABELS.get(index).copied().unwrap_or("");
        html.push_str("<div><dt>");
        html.push_str(label);
        html.push_str("</dt><dd>");
        html.push_str(&escape(value));
        html.push_str("</dd></div>");
    }
    html
}

fn info_html(cond: &Condition) -> String {
    let mut crit = String::new();
    for item in cond.crit {
        crit.push_str("<li>");
        crit.push_str(&escape(item));
        crit.push_str("</li>");
    }
    format!(
        "<h2>{}</h2><span class=\"tag\">{}</span><p>{}</p><h3>Key ECG features</h3><ul>{}</ul><h3>Common causes</h3><p>{}</p><div class=\"pearl\"><strong>Clinical pearl: </strong>{}</div>",
        escape(cond.name),
        escape(cond.tag),
        escape(cond.summary),
        crit,
        escape(cond.causes),
        escape(cond.pearl)
    )
}

/// The page injected its own copy with `innerHTML`; the copy is trusted, but the
/// escapes keep a stray angle bracket in a caption from becoming markup.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}
