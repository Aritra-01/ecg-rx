//! The 12-lead monitor lab.
//!
//! A port of `index.html`'s inline script. The numbers come from `model_api`
//! (the recorded port of the page's `sig()`); this file owns everything the page
//! drew with them: the scrolling monitor sweep, the millimetre paper, the 12-lead
//! sheet, the condition picker and the panels that explain what is on screen.
//!
//! The page's geometry constants are kept as they were: a 5 s sweep window at
//! 4 px/mm, 25 mm/s paper, a 262 Ã— 128 mm 12-lead sheet.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::prelude::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use web_sys::{Document, Element, Window};

use crate::conditions::{self, Condition};
use crate::dom;
use crate::draw;
use crate::model_api;

const MON_H: f64 = 200.0;
const MON_PXMM: f64 = 4.0;
const MON_WIN: f64 = 5.0;
const MON_MID: f64 = 110.0;
const STEP: f64 = 1.0 / 250.0;
/// `LOOP` in the source: the rhythm generator's table is 240 s long.
const LOOP: f64 = 240.0;
/// The page's auto-tour dwell, in milliseconds.
const TOUR_STEP_MS: f64 = 5200.0;

/// The rhythm's events, parsed once per condition so the glow can binary-search
/// them every frame instead of re-reading JSON.
#[derive(Default)]
struct RhythmCache {
    atrial: Vec<(f64, f64)>,
    ventricular: Vec<(f64, f64, f64, String)>,
}

/// `pulse(dt, dur)` from the page: a lamp lights when an impulse passes.
fn pulse(dt: f64, dur: f64) -> f64 {
    if (0.0..dur).contains(&dt) {
        1.0 - 0.6 * dt / dur
    } else {
        0.0
    }
}

struct Lab {
    window: Window,
    document: Document,
    condition: String,
    lead: String,
    playing: bool,
    speed: f64,
    beep: bool,
    sim_t: f64,
    last_frame: f64,
    mon_width: f64,
    mon_last_t: f64,
    mon_px: Option<f64>,
    mon_py: f64,
    rhythm: RhythmCache,
    tour_on: bool,
    tour_next: f64,
    beep_context: Option<web_sys::AudioContext>,
}

pub fn start(window: &Window, document: &Document) -> Result<(), JsValue> {
    let width = dom::qs(document, "#monWrap")
        .map(|wrap| wrap.client_width() as f64)
        .filter(|width| *width > 0.0)
        .unwrap_or(880.0);

    let state = Rc::new(RefCell::new(Lab {
        window: window.clone(),
        document: document.clone(),
        condition: "normal".to_string(),
        lead: "II".to_string(),
        playing: true,
        speed: 1.0,
        beep: false,
        sim_t: 0.0,
        last_frame: window.performance().map(|p| p.now()).unwrap_or(0.0),
        mon_width: width,
        mon_last_t: 0.0,
        mon_px: None,
        mon_py: 0.0,
        rhythm: RhythmCache::default(),
        tour_on: false,
        tour_next: 0.0,
        beep_context: None,
    }));

    {
        let mut lab = state.borrow_mut();
        lab.paint_paper();
    }
    build_picker(&state);
    build_leads(&state);
    wire_controls(&state);
    {
        let hash = window.location().hash().unwrap_or_default();
        let requested = hash.trim_start_matches('#').to_string();
        let id = if conditions::get(&requested).is_some() { requested } else { "normal".to_string() };
        let mut lab = state.borrow_mut();
        lab.apply_condition(&id);
    }
    animate(&state);
    Ok(())
}

/// One frame per animation frame, for ever: the page's `frame(now)`.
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

// ---------------------------------------------------------------- the UI

/// `buildUI()` for the conditions: one chip per condition, grouped.
fn build_picker(state: &Rc<RefCell<Lab>>) {
    let document = state.borrow().document.clone();
    let Some(picker) = dom::qs(&document, "#picker") else {
        return;
    };
    for group in conditions::groups() {
        let Some(row) = dom::append(&document, &picker, "div", "grp", "") else {
            continue;
        };
        dom::append(&document, &row, "span", "grp-label", group);
        for condition in conditions::CONDITIONS.iter().filter(|c| c.group == group) {
            let Some(chip) = dom::append(&document, &row, "button", "chip", condition.name) else {
                continue;
            };
            let _ = chip.set_attribute("data-id", condition.id);
            let id = condition.id.to_string();
            let state = Rc::clone(state);
            dom::on_click(&chip, move || {
                state.borrow_mut().apply_condition(&id);
            });
        }
    }
}

/// `buildUI()` for the leads.
fn build_leads(state: &Rc<RefCell<Lab>>) {
    let document = state.borrow().document.clone();
    let Some(leads) = dom::qs(&document, "#leads") else {
        return;
    };
    for lead in model_api::leads() {
        let Some(button) = dom::append(&document, &leads, "button", "", lead) else {
            continue;
        };
        let _ = button.set_attribute("data-l", lead);
        let name = lead.to_string();
        let state = Rc::clone(state);
        dom::on_click(&button, move || {
            state.borrow_mut().apply_lead(&name);
        });
    }
}

/// Pause/play, the speed segments, the beep, the auto-tour, the keyboard and the
/// deep link â€” every control the page had, wired to the ids it actually ships.
fn wire_controls(state: &Rc<RefCell<Lab>>) {
    let document = state.borrow().document.clone();

    // Pause / play: the label and the icon swap, as the page did.
    if let Some(button) = dom::qs(&document, "#play") {
        let state = Rc::clone(state);
        let handle = button.clone();
        dom::on_click(&button, move || {
            {
                let mut lab = state.borrow_mut();
                lab.playing = !lab.playing;
                lab.tour_on = false;
                dom::set_text(&lab.document, "#playLabel", if lab.playing { "Pause" } else { "Play" });
                let icon = if lab.playing {
                    "<path fill=\"currentColor\" d=\"M6 4h4v16H6zM14 4h4v16h-4z\"/>"
                } else {
                    "<path fill=\"currentColor\" d=\"M7 4.5v15l12-7.5z\"/>"
                };
                dom::set_html(&lab.document, "#playIcon", icon);
            }
            let lab = state.borrow();
            let _ = handle.set_attribute("aria-pressed", if lab.playing { "true" } else { "false" });
            if !lab.playing {
                dom::set_text(&lab.document, "#rxTour", "Auto-tour");
                let _ = dom::qs(&lab.document, "#rxTour").map(|b| b.set_attribute("aria-pressed", "false"));
            }
        });
    }

    // Speed: a segmented control of `data-sp` buttons, not a slider.
    for segment in dom::qsa(&document, "#speed button") {
        let state = Rc::clone(state);
        let pressed = segment.clone();
        dom::on_click(&segment, move || {
            let mut lab = state.borrow_mut();
            if let Some(value) = pressed.get_attribute("data-sp").and_then(|value| value.parse::<f64>().ok()) {
                lab.speed = value.clamp(0.25, 4.0);
            }
            for button in dom::qsa(&lab.document, "#speed button") {
                let on = button.get_attribute("data-sp") == pressed.get_attribute("data-sp");
                let _ = button.set_attribute("aria-pressed", if on { "true" } else { "false" });
            }
        });
    }

    // Beep: the click is the user gesture the audio context needs.
    if let Some(button) = dom::qs(&document, "#beep") {
        let state = Rc::clone(state);
        let handle = button.clone();
        dom::on_click(&button, move || {
            let mut lab = state.borrow_mut();
            if lab.beep_context.is_none() {
                if let Ok(context) = web_sys::AudioContext::new() {
                    let _ = context.resume();
                    lab.beep_context = Some(context);
                }
            }
            lab.beep = !lab.beep;
            let _ = handle.set_attribute("aria-pressed", if lab.beep { "true" } else { "false" });
            let _ = handle.set_text_content(Some(if lab.beep { "Beep on" } else { "Beep off" }));
            if lab.beep {
                lab.beep_once();
            }
        });
    }

    // Auto-tour: the page used setInterval(5200); the frame loop drives it here.
    if let Some(button) = dom::qs(&document, "#rxTour") {
        let state = Rc::clone(state);
        let handle = button.clone();
        dom::on_click(&button, move || {
            let mut lab = state.borrow_mut();
            lab.tour_on = !lab.tour_on;
            lab.tour_next = lab.last_frame + TOUR_STEP_MS;
            let _ = handle.set_attribute("aria-pressed", if lab.tour_on { "true" } else { "false" });
            let _ = handle.set_text_content(Some(if lab.tour_on { "Stop tour" } else { "Auto-tour" }));
        });
    }

    // Keyboard: space pauses, arrows step the condition, 1â€“9 pick a lead.
    {
        let state = Rc::clone(state);
        let callback = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |event: web_sys::KeyboardEvent| {
            let target = event.target();
            let tag = target
                .and_then(|node| node.dyn_into::<web_sys::Element>().ok())
                .map(|element| element.tag_name())
                .unwrap_or_default();
            if matches!(tag.as_str(), "INPUT" | "TEXTAREA" | "SELECT") || event.ctrl_key() || event.meta_key() || event.alt_key() {
                return;
            }
            let mut lab = state.borrow_mut();
            match event.key().as_str() {
                " " => {
                    if tag == "BUTTON" {
                        return;
                    }
                    event.prevent_default();
                    lab.playing = !lab.playing;
                    lab.tour_on = false;
                    dom::set_text(&lab.document, "#rxTour", "Auto-tour");
                    dom::set_text(&lab.document, "#playLabel", if lab.playing { "Pause" } else { "Play" });
                }
                "ArrowRight" | "ArrowLeft" => {
                    event.prevent_default();
                    lab.step_condition(if event.key() == "ArrowRight" { 1 } else { -1 }, false);
                }
                key if key.len() == 1 && key.as_bytes()[0].is_ascii_digit() && key != "0" => {
                    let index = (key.as_bytes()[0] - b'1') as usize;
                    if let Some(lead) = model_api::leads().get(index).copied() {
                        event.prevent_default();
                        lab.apply_lead(lead);
                        lab.tour_on = false;
                    }
                }
                _ => {}
            }
        });
        let _ = document.add_event_listener_with_callback("keydown", callback.as_ref().unchecked_ref());
        callback.forget();
    }

    // Deep links: `#af` selects a condition, and hash edits while open follow.
    {
        let listener_state = Rc::clone(state);
        let inner = Rc::clone(state);
        let callback = Closure::<dyn FnMut(web_sys::Event)>::new(move |_event: web_sys::Event| {
            let hash = inner.borrow().window.location().hash().unwrap_or_default();
            let id = hash.trim_start_matches('#').to_string();
            if !id.is_empty() && conditions::get(&id).is_some() {
                inner.borrow_mut().apply_condition(&id);
            }
        });
        let window = listener_state.borrow().window.clone();
        let _ = window.add_event_listener_with_callback("hashchange", callback.as_ref().unchecked_ref());
        callback.forget();
    }
}

// ---------------------------------------------------------------- drawing

impl Lab {
    /// The page's `beep()`: an 880 Hz blip with a 5 ms attack and an 80 ms decay.
    fn beep_once(&self) {
        let Some(context) = &self.beep_context else {
            return;
        };
        let Ok(oscillator) = context.create_oscillator() else {
            return;
        };
        let Ok(gain) = context.create_gain() else {
            return;
        };
        let start = context.current_time();
        oscillator.frequency().set_value(880.0);
        let level = gain.gain();
        level.set_value_at_time(0.0001, start);
        let _ = level.exponential_ramp_to_value_at_time(0.25, start + 0.005);
        let _ = level.exponential_ramp_to_value_at_time(0.0001, start + 0.08);
        use wasm_bindgen::JsCast as _;
        let oscillator_node: &web_sys::AudioNode = oscillator.as_ref();
        let gain_node: &web_sys::AudioNode = gain.as_ref();
        let destination_node = context.destination();
        let destination: &web_sys::AudioNode = destination_node.as_ref();
        if oscillator_node.connect_with_audio_node(gain_node).is_err() {
            return;
        }
        if gain_node.connect_with_audio_node(destination).is_err() {
            return;
        }
        let source: &web_sys::AudioScheduledSourceNode = oscillator.as_ref();
        let _ = source.start_with_when(start);
        let _ = source.stop_with_when(start + 0.1);
    }

    /// Steps to the next or previous condition, wrapping. The tour keeps running;
    /// a key press stops it.
    fn step_condition(&mut self, delta: i32, keep_tour: bool) {
        let ids = model_api::conditions();
        if ids.is_empty() {
            return;
        }
        let current = ids.iter().position(|id| *id == self.condition).unwrap_or(0) as i32;
        let next = (current + delta).rem_euclid(ids.len() as i32) as usize;
        let id = ids[next].to_string();
        let was_touring = self.tour_on;
        self.apply_condition(&id);
        if keep_tour {
            self.tour_on = was_touring;
            return;
        }
        self.tour_on = false;
        dom::set_text(&self.document, "#rxTour", "Auto-tour");
        if let Some(button) = dom::qs(&self.document, "#rxTour") {
            let _ = button.set_attribute("aria-pressed", "false");
        }
    }
    /// The page's `frame(now)`: advance the clock and extend the sweep.
    fn tick(&mut self, now: f64) {
        let dt = ((now - self.last_frame) / 1000.0).clamp(0.0, 0.1);
        self.last_frame = now;
        if self.playing {
            let previous = self.sim_t;
            self.sim_t += dt * self.speed;
            if self.sim_t >= LOOP - 1.0 {
                self.sim_t = 0.0;
                self.mon_last_t = 0.0;
            }
            self.draw_monitor();
            if self.beep && self.beep_context.is_some() {
                let crossed = self
                    .rhythm
                    .ventricular
                    .iter()
                    .any(|(t0, ..)| *t0 > previous && *t0 <= self.sim_t);
                if crossed {
                    self.beep_once();
                }
            }
        }
        if self.tour_on && now >= self.tour_next {
            self.tour_next = now + TOUR_STEP_MS;
            self.step_condition(1, true);
        }
        self.update_diag();
    }

    /// `updateDiag(t)`: the conduction diagram's lamps follow the rhythm's own
    /// events â€” the SA node fires, the AV node pauses, the bundle branches light
    /// as the impulse arrives, and the flutter/re-entry dots orbit.
    fn update_diag(&self) {
        let Some(condition) = conditions::get(&self.condition) else {
            return;
        };
        let flag = |key: &str| condition.diag.iter().any(|(name, _)| *name == key);
        let block_at = condition
            .diag
            .iter()
            .find(|(name, _)| *name == "blockAt")
            .map(|(_, value)| *value);
        let t = self.sim_t;
        let (mut atr, mut sa, mut av, mut his, mut ven, mut blk, mut ect, mut acc) =
            (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);

        for (time, conducted) in &self.rhythm.atrial {
            if *time < t - 0.5 || *time > t {
                continue;
            }
            let dt = t - time;
            atr = atr.max(pulse(dt, 0.12));
            sa = sa.max(pulse(dt, 0.07));
            if *conducted == 0.0 && block_at.is_some() {
                blk = blk.max(pulse(dt - 0.13, 0.22));
            }
        }
        for (t0, pr, _qt, kind) in &self.rhythm.ventricular {
            if *t0 < t - 0.5 || *t0 > t + 0.4 {
                continue;
            }
            let dt = t - t0;
            if kind == "n" {
                if *pr > 0.0 {
                    if dt >= -pr + 0.09 && dt < 0.01 {
                        av = av.max(0.85);
                    }
                } else {
                    av = av.max(pulse(dt + 0.05, 0.06));
                }
                his = his.max(pulse(dt + 0.015, 0.06));
                if flag("acc") {
                    acc = acc.max(pulse(dt + 0.01, 0.07));
                }
            } else {
                ect = ect.max(pulse(dt + 0.01, 0.1));
            }
            ven = ven.max(pulse(dt, 0.14));
        }

        let quiet = flag("af") || flag("fl");
        set_glow(&self.document, "#gAtr", if quiet { 0.0 } else { atr * 0.55 });
        set_glow(&self.document, "#gTract", if quiet { 0.0 } else { atr * 0.9 });
        set_glow(&self.document, "#gSA", if quiet { 0.0 } else { sa });
        set_glow(&self.document, "#gAV", av);
        set_glow(&self.document, "#gHis", his);
        set_glow(&self.document, "#gRB", if flag("xrb") { 0.0 } else { his });
        set_glow(&self.document, "#gLB", if flag("xlb") { 0.0 } else { his });
        set_glow(&self.document, "#gVen", if flag("vf") { 0.0 } else { ven * 0.55 });
        set_glow(&self.document, "#gEct", ect);
        set_glow(&self.document, "#gAcc", acc);
        set_glow(&self.document, "#gBlockAV", if block_at == Some("av") { blk } else { 0.0 });
        set_glow(&self.document, "#gBlockHis", if block_at == Some("his") { blk } else { 0.0 });

        if flag("fl") {
            let angle = 2.0 * std::f64::consts::PI * t / 0.2;
            orbit(&self.document, "#flDot", 98.0 + 24.0 * angle.cos(), 84.0 + 24.0 * angle.sin());
            set_glow(&self.document, "#gAtr", 0.15);
        }
        if flag("re") {
            let angle = 2.0 * std::f64::consts::PI * t / (60.0 / 180.0);
            orbit(&self.document, "#reDot", 150.0 + 16.0 * angle.cos(), 128.0 + 16.0 * angle.sin());
        }
        for (selector, rate, factor) in [("#afDots", 23.0, 0.9), ("#vfDots", 17.0, 0.85)] {
            let lit = if selector == "#afDots" { flag("af") } else { flag("vf") };
            if !lit {
                continue;
            }
            for (index, circle) in dom::qsa(&self.document, &format!("{selector} circle")).iter().enumerate() {
                let wobble = (t * (rate + index as f64 * 3.7) + index as f64 * 1.9).sin();
                set_opacity(circle, (0.5 + 0.5 * wobble) * factor);
            }
        }
    }

    /// `drawMon()`: extend the trace to now, wrap at the window edge, and erase a
    /// nib ahead of the cursor so the sweep reads clean.
    fn draw_monitor(&mut self) {
        let Some((_, context)) = dom::canvas_2d(&self.document, "#monTrace") else {
            return;
        };
        let width = self.mon_width;
        if width <= 0.0 {
            return;
        }
        let mut start = self.mon_last_t;
        if self.sim_t - start > MON_WIN {
            start = self.sim_t - MON_WIN * 0.98;
        }
        let count = (((self.sim_t - start) / STEP).floor() as usize).max(0);
        if count == 0 {
            return;
        }
        let times: Vec<f64> = (1..=count).map(|i| start + STEP * i as f64).collect();
        let values = model_api::sample(&self.condition, &self.lead, &times);

        context.set_stroke_style_str(&dom::css_var(&self.window, "--trace"));
        context.set_line_width(1.7);
        context.set_line_join("round");
        context.set_line_cap("round");
        context.begin_path();
        if let Some(px) = self.mon_px {
            context.move_to(px, self.mon_py);
        }
        for (time, value) in times.iter().zip(values.iter()) {
            let x = ((time % MON_WIN) / MON_WIN) * width;
            let y = MON_MID - value * MON_PXMM * 10.0;
            match self.mon_px {
                Some(px) if x >= px => context.line_to(x, y),
                _ => {
                    context.stroke();
                    context.begin_path();
                    context.move_to(x, y);
                }
            }
            self.mon_px = Some(x);
            self.mon_py = y;
        }
        context.stroke();
        if let Some(px) = self.mon_px {
            context.clear_rect(px + 2.0, 0.0, 16.0, MON_H);
            if px + 18.0 > width {
                context.clear_rect(0.0, 0.0, px + 18.0 - width, MON_H);
            }
        }
        self.mon_last_t = times.last().copied().unwrap_or(self.mon_last_t);
    }

    /// The paper under the sweep, drawn once.
    fn paint_paper(&mut self) {
        let width = self.mon_width;
        let Some((canvas, context)) = dom::canvas_2d(&self.document, "#monGrid") else {
            return;
        };
        let _ = draw::setup_canvas(&canvas, width, MON_H, dom::dpr(&self.window));
        draw::grid(
            &context,
            width,
            MON_H,
            MON_PXMM,
            &dom::css_var(&self.window, "--paper"),
            &dom::css_var(&self.window, "--grid1"),
            &dom::css_var(&self.window, "--grid2"),
        );
        if let Some((trace, _)) = dom::canvas_2d(&self.document, "#monTrace") {
            let _ = draw::setup_canvas(&trace, width, MON_H, dom::dpr(&self.window));
        }
    }

    /// `setCond(id)`: the model rebinds, every panel follows.
    fn apply_condition(&mut self, id: &str) {
        let Some(condition) = conditions::get(id) else {
            return;
        };
        self.condition = condition.id.to_string();
        self.rhythm = parse_rhythm(condition.id);
        dom::set_text(&self.document, "#monTitle", condition.name);
        for chip in dom::qsa(&self.document, ".chip") {
            let pressed = chip.get_attribute("data-id").as_deref() == Some(condition.id);
            let _ = chip.set_attribute("aria-pressed", if pressed { "true" } else { "false" });
        }
        self.paint_readout(condition);
        self.paint_info(condition);
        self.paint_diag(condition);
        self.paint_bpm(condition);
        if let Some((canvas, context)) = dom::canvas_2d(&self.document, "#monTrace") {
            draw::clear(&canvas, &context);
        }
        self.mon_px = None;
        self.mon_last_t = (self.sim_t - MON_WIN * 0.98).max(0.0);
        self.draw_monitor();
        self.draw_sheet();
        let lead = condition.lead.to_string();
        self.apply_lead(&lead);
        // The page kept a shareable deep link in the hash.
        if let Ok(history) = self.window.history() {
            let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&format!("#{}", condition.id)));
        }
    }

    /// `setLead(L)`: which lead the monitor traces.
    fn apply_lead(&mut self, lead: &str) {
        self.lead = lead.to_string();
        for button in dom::qsa(&self.document, "#leads button") {
            let pressed = button.get_attribute("data-l").as_deref() == Some(lead);
            let _ = button.set_attribute("aria-pressed", if pressed { "true" } else { "false" });
        }
        dom::set_text(&self.document, "#monLead", lead);
        if let Some((canvas, context)) = dom::canvas_2d(&self.document, "#monTrace") {
            draw::clear(&canvas, &context);
        }
        self.mon_px = None;
        self.mon_last_t = (self.sim_t - MON_WIN * 0.98).max(0.0);
        self.draw_monitor();
    }

    fn paint_readout(&self, condition: &Condition) {
        const LABELS: [&str; 5] = ["Rate (bpm)", "Rhythm", "PR", "QRS", "QTc"];
        let mut html = String::new();
        for (index, value) in condition.read.iter().enumerate() {
            let label = LABELS.get(index).copied().unwrap_or("");
            html.push_str(&format!("<div><dt>{}</dt><dd>{}</dd></div>", escape(label), escape(value)));
        }
        dom::set_html(&self.document, "#readout", &html);
    }

    fn paint_info(&self, condition: &Condition) {
        let mut html = format!(
            "<h2>{}</h2><span class=\"tag\">{}</span><p>{}</p><h3>Key ECG features</h3><ul>",
            escape(condition.name),
            escape(condition.tag),
            escape(condition.summary),
        );
        for item in condition.crit {
            html.push_str(&format!("<li>{}</li>", escape(item)));
        }
        html.push_str(&format!(
            "</ul><h3>Common causes</h3><p>{}</p><h3>Pearl</h3><p>{}</p>",
            escape(condition.causes),
            escape(condition.pearl),
        ));
        dom::set_html(&self.document, "#info", &html);
    }

    /// The conduction diagram's lamps, straight from the condition's `diag` flags
    /// (`"1"` means on, an enum value like `"av"` names which node blocks).
    fn paint_diag(&self, condition: &Condition) {
        for lamp in [
            "xAV", "xRB", "xLB", "acc", "ect", "flLoop", "flDot", "reLoop", "reDot", "injAnt", "injInf",
            "injSub", "hbg", "venP",
        ] {
            let on = condition.diag.iter().any(|(key, _)| *key == lamp);
            dom::toggle_class_all(&self.document, &format!("#{lamp}"), "on", on);
        }
        for (flag, selector) in [("af", "#afDots"), ("vf", "#vfDots")] {
            let shown = condition.diag.iter().any(|(key, _)| *key == flag);
            if let Some(element) = dom::qs(&self.document, selector) {
                set_display(&element, if shown { "" } else { "none" });
            }
        }
    }

    /// `#rxBpm`: the badge follows the atrial rate; the arrest rhythms show a dash,
    /// exactly as the page did.
    fn paint_bpm(&self, condition: &Condition) {
        if matches!(condition.rhythm_type, "vf" | "asys") {
            dom::set_text(&self.document, "#rxBpm", "\u{2014}");
            return;
        }
        if let Some(rate) = condition.atrial.or(condition.rate) {
            dom::set_text(&self.document, "#rxBpm", &format!("{rate:.0}"));
        }
    }

    /// `draw12()`: the 262 Ã— 128 mm sheet, four rows at 25 mm/s.
    fn draw_sheet(&mut self) {
        let Some((canvas, _)) = dom::canvas_2d(&self.document, "#twCv") else {
            return;
        };
        let wrap_width = dom::qs(&self.document, "#twWrap")
            .map(|wrap| wrap.client_width() as f64)
            .filter(|width| *width > 0.0)
            .unwrap_or(880.0);
        let pxmm = (wrap_width / 262.0).max(3.0);
        let width = 262.0 * pxmm;
        let height = 128.0 * pxmm;
        let Some(context) = draw::setup_canvas(&canvas, width, height, dom::dpr(&self.window)) else {
            return;
        };
        draw::grid(
            &context,
            width,
            height,
            pxmm,
            &dom::css_var(&self.window, "--paper"),
            &dom::css_var(&self.window, "--grid1"),
            &dom::css_var(&self.window, "--grid2"),
        );

        let rows: [[&str; 4]; 3] = [
            ["I", "aVR", "V1", "V4"],
            ["II", "aVL", "V2", "V5"],
            ["III", "aVF", "V3", "V6"],
        ];
        let trace = dom::css_var(&self.window, "--trace");
        let ink = dom::css_var(&self.window, "--ink");
        context.set_line_width(1.4);
        context.set_line_join("round");
        context.set_font("700 12px 'Atkinson Hyperlegible', system-ui, sans-serif");
        context.set_text_baseline("middle");
        context.set_text_align("left");

        for row in 0..4 {
            let baseline = (row as f64 * 30.0 + 18.0) * pxmm;
            context.set_stroke_style_str(&trace);
            context.begin_path();
            context.move_to(pxmm, baseline);
            context.line_to(3.0 * pxmm, baseline);
            context.line_to(3.0 * pxmm, baseline - 10.0 * pxmm);
            context.line_to(8.0 * pxmm, baseline - 10.0 * pxmm);
            context.line_to(8.0 * pxmm, baseline);
            context.line_to(10.0 * pxmm, baseline);
            context.stroke();

            let segments: Vec<(&str, f64, f64, f64)> = if row < 3 {
                rows[row]
                    .iter()
                    .enumerate()
                    .map(|(column, lead)| (*lead, 1.2 + 2.5 * column as f64, 2.5, 10.0 + 62.5 * column as f64))
                    .collect()
            } else {
                vec![("II", 1.2, 10.0, 10.0)]
            };

            for (index, (lead, begin, duration, offset_mm)) in segments.iter().enumerate() {
                let x0 = offset_mm * pxmm;
                let pixels = (duration * 25.0 * pxmm).round().max(1.0) as usize;
                let times: Vec<f64> = (0..=pixels).map(|x| begin + (x as f64) / (25.0 * pxmm)).collect();
                let values = model_api::sample(&self.condition, lead, &times);
                context.begin_path();
                for (step, value) in values.iter().enumerate() {
                    let x = x0 + step as f64;
                    let y = baseline - value * 10.0 * pxmm;
                    if step == 0 {
                        context.move_to(x, y);
                    } else {
                        context.line_to(x, y);
                    }
                }
                context.stroke();
                if index > 0 {
                    context.begin_path();
                    context.move_to(x0, baseline - 4.0 * pxmm);
                    context.line_to(x0, baseline + 4.0 * pxmm);
                    context.stroke();
                }
                context.set_fill_style_str(&ink);
                context.fill_text(lead, x0 + 1.5 * pxmm, baseline - 11.0 * pxmm).ok();
            }
        }
    }
}

/// The rhythm's events, read once from the model's `rhythm()` table.
fn parse_rhythm(condition: &str) -> RhythmCache {
    let json = model_api::rhythm_json(condition);
    let mut cache = RhythmCache::default();
    if let Some(items) = json.get("atrial").and_then(|value| value.as_array()) {
        for item in items {
            cache.atrial.push((
                item.get("t").and_then(|value| value.as_f64()).unwrap_or(0.0),
                item.get("c").and_then(|value| value.as_f64()).unwrap_or(1.0),
            ));
        }
    }
    if let Some(items) = json.get("ventricular").and_then(|value| value.as_array()) {
        for item in items {
            cache.ventricular.push((
                item.get("t0").and_then(|value| value.as_f64()).unwrap_or(0.0),
                item.get("pr").and_then(|value| value.as_f64()).unwrap_or(0.0),
                item.get("qt").and_then(|value| value.as_f64()).unwrap_or(0.0),
                item.get("kind").and_then(|value| value.as_str()).unwrap_or("n").to_string(),
            ));
        }
    }
    cache
}

/// Sets one lamp's opacity, as the page's `set()` helper did.
fn set_glow(document: &Document, selector: &str, value: f64) {
    if let Some(element) = dom::qs(document, selector) {
        set_opacity(&element, value.clamp(0.0, 1.0));
    }
}

/// Sets one element's opacity. The lamps are SVG `<g>` / `<circle>`, which are not
/// `HtmlElement`s â€” casting to one silently does nothing â€” so the style is written
/// through the `style` attribute, which both HTML and SVG accept.
fn set_opacity(element: &web_sys::Element, value: f64) {
    let _ = element.set_attribute("style", &format!("opacity:{value:.2}"));
}

/// Moves a dot around the diagram (`#flDot`, `#reDot`).
fn orbit(document: &Document, selector: &str, x: f64, y: f64) {
    if let Some(dot) = dom::qs(document, selector) {
        let _ = dot.set_attribute("cx", &format!("{x:.2}"));
        let _ = dot.set_attribute("cy", &format!("{y:.2}"));
    }
}

fn set_display(element: &Element, value: &str) {
    if let Some(html) = element.dyn_ref::<web_sys::HtmlElement>() {
        let _ = html.style().set_property("display", value);
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

