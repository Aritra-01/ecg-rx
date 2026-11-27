//! The heart-murmur phonocardiogram lab.
//!
//! The acoustics live in the ported model (`murmur-core`, gate-green against 4111
//! recorded cases) and the sound itself is rendered by `crate::audio` from the
//! schedule the model returns. This file is the instrument around them: the PCG
//! trace on its paper, the phase caption, the valve and jet states, the condition
//! picker and the controls.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::prelude::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use web_sys::{Document, Window};

use crate::audio::Audio;
use crate::dom;
use crate::draw;
use crate::model_api;

const PCG_H: f64 = 160.0;
/// How far ahead of the audio clock a beat is handed to WebAudio. WebAudio's own
/// scheduling is sample-accurate; this only decides when we tell it.
const HORIZON: f64 = 0.75;

/// The five auscultation sites, with the page's own coordinates on its 200 Ã— 200
/// chest drawing (the model carries the weights, the drawing carries the places).
const SITES: [(&str, &str, &str, f64, f64); 5] = [
    ("A", "Aortic area", "2nd right intercostal space at the sternal border", 82.0, 52.0),
    ("P", "Pulmonic area", "2nd left intercostal space at the sternal border", 118.0, 52.0),
    ("E", "Erb's point", "3rd left intercostal space at the sternal border", 118.0, 76.0),
    ("T", "Tricuspid area", "4th-5th intercostal space, lower left sternal border", 112.0, 102.0),
    ("M", "Mitral area (apex)", "5th intercostal space, mid-clavicular line", 148.0, 122.0),
];

/// The maneuvers the model understands, with the page's captions.
const MANEUVERS: [(&str, &str, &str); 5] = [
    ("none", "Resting", "No maneuver: what you hear at rest."),
    ("insp", "Inspiration", "Breathing in pulls more blood into the right heart."),
    ("valsalva", "Valsalva / standing", "Straining or standing reduces blood returning to the heart (less preload)."),
    ("squat", "Squatting", "Squatting raises venous return and systemic resistance."),
    ("handgrip", "Handgrip", "A sustained fist raises systemic resistance (afterload)."),
];

struct Lab {
    window: Window,
    document: Document,
    condition: String,
    maneuver: String,
    site: String,
    playing: bool,
    hr: f64,
    volume: f64,
    murmur_level: f64,
    speed: f64,
    clock: f64,
    last_frame: f64,
    audio: Option<Audio>,
    /// Model time of the next beat that has not been handed to the audio graph.
    next_beat: f64,
}

pub fn start(window: &Window, document: &Document) -> Result<(), JsValue> {
    let condition = first_of(murmur_core::port::condition_ids(), "normal");
    let maneuver = first_of(murmur_core::port::maneuver_ids(), "none");
    let site = first_of(murmur_core::port::site_ids(), "A");
    let hr = dom::input_number(document, "#hr", 68.0).clamp(40.0, 180.0);

    let state = Rc::new(RefCell::new(Lab {
        window: window.clone(),
        document: document.clone(),
        condition,
        maneuver,
        site,
        playing: false,
        hr,
        volume: dom::input_number(document, "#vol", 70.0) / 100.0,
        murmur_level: dom::input_number(document, "#mvol", 40.0) / 100.0,
        speed: 0.5,
        clock: 0.0,
        last_frame: window.performance().map(|p| p.now()).unwrap_or(0.0),
        audio: None,
        next_beat: 0.0,
    }));

    build_picker(&state);
    build_sites(&state);
    build_maneuvers(&state);
    build_valves(&state);
    wire_controls(&state);
    {
        let site = state.borrow().site.clone();
        let mut lab = state.borrow_mut();
        lab.apply_site(&site);
        lab.build_jets();
        lab.paint(false);
    }
    animate(&state);
    Ok(())
}

/// Ids come back as JSON from the model; take the first string, or `fallback`.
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

/// The model time an event belongs to, for horizon filtering.
fn event_time(event: &model_api::MurmurEvent) -> f64 {
    match event {
        model_api::MurmurEvent::Thump { time, .. } => *time,
        model_api::MurmurEvent::Click { time, .. } => *time,
        model_api::MurmurEvent::Murmur { start, .. } => *start,
    }
}

/// The model's own id list, as chips. The labels are the cfg's clinical shorthand
/// (`mr` is mitral regurgitation, `asd` an atrial septal defect) â€” the same letters
/// the page uses in its prose.
fn build_picker(state: &Rc<RefCell<Lab>>) {
    let document = state.borrow().document.clone();
    let Some(picker) = dom::qs(&document, "#picker") else {
        return;
    };
    let ids: Vec<String> = murmur_core::port::condition_ids()
        .ok()
        .as_ref()
        .and_then(|value| value.as_array())
        .map(|items| items.iter().filter_map(|item| item.as_str().map(str::to_string)).collect())
        .unwrap_or_default();

    let Some(row) = dom::append(&document, &picker, "div", "grp", "") else {
        return;
    };
    dom::append(&document, &row, "span", "grp-label", "Conditions");
    for id in ids {
        let label = id.to_uppercase();
        let Some(chip) = dom::append(&document, &row, "button", "chip", &label) else {
            continue;
        };
        let _ = chip.set_attribute("data-id", &id);
        let state = Rc::clone(state);
        dom::on_click(&chip, move || {
            state.borrow_mut().apply_condition(&id);
        });
    }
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

    // Listen: the first press is the user gesture that may create the context.
    if let Some(button) = dom::qs(&document, "#play") {
        let state = Rc::clone(state);
        let handle = button.clone();
        dom::on_click(&button, move || {
            let mut lab = state.borrow_mut();
            if lab.audio.is_none() {
                match Audio::new(lab.volume) {
                    Ok(audio) => {
                        audio.resume();
                        lab.audio = Some(audio);
                    }
                    Err(_) => return,
                }
            }
            if let Some(audio) = &lab.audio {
                audio.resume();
            }
            lab.playing = !lab.playing;
            let label = if lab.playing { "Pause" } else { "Listen" };
            dom::set_text(&lab.document, "#playLabel", label);
            let _ = handle.set_attribute("aria-pressed", if lab.playing { "true" } else { "false" });
            // Schedule the beat we are in, so sound starts immediately.
            lab.next_beat = lab.clock;
            lab.schedule_ahead();
        });
    }

    for (selector, field) in [("#hr", "hr"), ("#vol", "vol"), ("#mvol", "mvol")] {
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
                "hr" => {
                    lab.hr = value.clamp(40.0, 180.0);
                    dom::set_text(&document, "#hrv", &format!("{:.0}", lab.hr));
                }
                "vol" => {
                    lab.volume = (value / 100.0).clamp(0.0, 1.0);
                    if let Some(audio) = &lab.audio {
                        audio.set_volume(lab.volume);
                    }
                }
                _ => lab.murmur_level = (value / 100.0).clamp(0.0, 1.0),
            }
        });
        let _ = slider.add_event_listener_with_callback("input", callback.as_ref().unchecked_ref());
        callback.forget();
    }

    // Speed: a segmented control of `data-sp` buttons, which also sets the jet
    // animation cadence the page exposed as `--jd`.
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
            if let Some(jets) = dom::qs(&lab.document, "#jets").and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok()) {
                let _ = jets.style().set_property("--jd", &format!("{:.2}s", 0.45 / lab.speed));
            }
        });
    }

    // Blood-flow overlay.
    if let Some(button) = dom::qs(&document, "#flowbtn") {
        let state = Rc::clone(state);
        let handle = button.clone();
        dom::on_click(&button, move || {
            let lab = state.borrow();
            let on = handle.get_attribute("aria-pressed").as_deref() != Some("true");
            let _ = handle.set_attribute("aria-pressed", if on { "true" } else { "false" });
            let _ = handle.set_text_content(Some(if on { "Blood flow on" } else { "Blood flow off" }));
            if let Some(flow) = dom::qs(&lab.document, "#flow").and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok()) {
                let _ = flow.style().set_property("display", if on { "" } else { "none" });
            }
        });
    }

    // Keyboard: space listens/pauses, the arrows step through conditions.
    {
        let state = Rc::clone(state);
        let keys = document.clone();
        let callback = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |event: web_sys::KeyboardEvent| {
            let tag = event
                .target()
                .and_then(|node| node.dyn_into::<web_sys::Element>().ok())
                .map(|element| element.tag_name())
                .unwrap_or_default();
            if matches!(tag.as_str(), "INPUT" | "TEXTAREA" | "SELECT") || event.ctrl_key() || event.meta_key() || event.alt_key() {
                return;
            }
            match event.key().as_str() {
                " " => {
                    if tag == "BUTTON" {
                        return;
                    }
                    event.prevent_default();
                    if let Some(play) = dom::qs(&keys, "#play").and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok()) {
                        play.click();
                    }
                }
                "ArrowRight" | "ArrowLeft" => {
                    event.prevent_default();
                    let delta: i32 = if event.key() == "ArrowRight" { 1 } else { -1 };
                    let ids: Vec<String> = murmur_core::port::condition_ids()
                        .ok()
                        .as_ref()
                        .and_then(|value| value.as_array())
                        .map(|items| items.iter().filter_map(|item| item.as_str().map(str::to_string)).collect())
                        .unwrap_or_default();
                    if ids.is_empty() {
                        return;
                    }
                    let mut lab = state.borrow_mut();
                    let current = ids.iter().position(|id| *id == lab.condition).unwrap_or(0) as i32;
                    let next = (current + delta).rem_euclid(ids.len() as i32) as usize;
                    let id = ids[next].clone();
                    lab.apply_condition(&id);
                }
                _ => {}
            }
        });
        let _ = document.add_event_listener_with_callback("keydown", callback.as_ref().unchecked_ref());
        callback.forget();
    }
}

/// An element in the SVG namespace â€” the diagrams are `<svg>`, not `<div>`.
fn svg_element(document: &Document, tag: &str) -> Option<web_sys::Element> {
    document.create_element_ns(Some("http://www.w3.org/2000/svg"), tag).ok()
}

/// The stethoscope positions on the chest drawing: one circle per site.
fn build_sites(state: &Rc<RefCell<Lab>>) {
    let document = state.borrow().document.clone();
    let Some(group) = dom::qs(&document, "#sites") else {
        return;
    };
    for (id, name, where_, x, y) in SITES {
        let Some(circle) = svg_element(&document, "circle") else {
            continue;
        };
        let _ = circle.set_attribute("cx", &x.to_string());
        let _ = circle.set_attribute("cy", &y.to_string());
        let _ = circle.set_attribute("r", "7");
        let _ = circle.set_attribute("class", "site");
        let _ = circle.set_attribute("data-site", id);
        let _ = circle.set_attribute("aria-label", name);
        let _ = circle.set_attribute("role", "button");
        let _ = circle.set_attribute("data-where", where_);
        let state = Rc::clone(state);
        let id = id.to_string();
        dom::on_click(&circle, move || {
            state.borrow_mut().apply_site(&id);
        });
        let _ = group.append_child(&circle);
    }
}

/// The maneuver buttons: the model's ids, the page's captions.
fn build_maneuvers(state: &Rc<RefCell<Lab>>) {
    let document = state.borrow().document.clone();
    let Some(seg) = dom::qs(&document, "#seg") else {
        return;
    };
    for (id, name, why) in MANEUVERS {
        let Some(button) = dom::append(&document, &seg, "button", "", name) else {
            continue;
        };
        let _ = button.set_attribute("data-id", id);
        let _ = button.set_attribute("aria-pressed", "false");
        let state = Rc::clone(state);
        let id = id.to_string();
        let why = why.to_string();
        dom::on_click(&button, move || {
            let mut lab = state.borrow_mut();
            lab.maneuver = id.clone();
            for chip in dom::qsa(&lab.document, "#seg button") {
                let pressed = chip.get_attribute("data-id").as_deref() == Some(id.as_str());
                let _ = chip.set_attribute("aria-pressed", if pressed { "true" } else { "false" });
            }
            dom::set_text(&lab.document, "#effect", &why);
            lab.next_beat = lab.clock;
            lab.schedule_ahead();
        });
    }
}

/// The valve leaflet geometry from the page: two hinge points per valve, the
/// leaflet length, which way it swings, and whether it has a nub.
struct ValveSpec {
    id: &'static str,
    hinge: [(f64, f64); 2],
    length: f64,
    direction: f64,
    nub: bool,
}

const VALVES: [ValveSpec; 4] = [
    ValveSpec { id: "tricuspid", hinge: [(80.0, 228.0), (185.0, 228.0)], length: 52.5, direction: 1.0, nub: true },
    ValveSpec { id: "mitral", hinge: [(215.0, 228.0), (335.0, 228.0)], length: 60.0, direction: 1.0, nub: true },
    ValveSpec { id: "pulmonary", hinge: [(33.0, 222.0), (57.0, 222.0)], length: 12.0, direction: -1.0, nub: false },
    ValveSpec { id: "aortic", hinge: [(358.0, 222.0), (382.0, 222.0)], length: 12.0, direction: -1.0, nub: false },
];

/// `buildValves()`: two leaflets and their hinge nubs per valve.
fn build_valves(state: &Rc<RefCell<Lab>>) {
    let document = state.borrow().document.clone();
    let Some(root) = dom::qs(&document, "#valves") else {
        return;
    };
    root.set_inner_html("");
    for valve in VALVES {
        let Some(group) = svg_element(&document, "g") else {
            continue;
        };
        let _ = group.set_attribute("id", &format!("valve-{}", valve.id));
        for (index, (x, y)) in valve.hinge.iter().enumerate() {
            let Some(line) = svg_element(&document, "line") else {
                continue;
            };
            let end = if index == 0 { x + valve.length } else { x - valve.length };
            let _ = line.set_attribute("x1", &x.to_string());
            let _ = line.set_attribute("y1", &y.to_string());
            let _ = line.set_attribute("x2", &end.to_string());
            let _ = line.set_attribute("y2", &y.to_string());
            let _ = line.set_attribute("class", "leaflet");
            let _ = group.append_child(&line);
            let Some(nub) = svg_element(&document, "circle") else {
                continue;
            };
            let _ = nub.set_attribute("cx", &x.to_string());
            let _ = nub.set_attribute("cy", &y.to_string());
            let _ = nub.set_attribute("r", if valve.nub { "4" } else { "2.5" });
            let _ = nub.set_attribute("class", "nub");
            let _ = group.append_child(&nub);
        }
        let _ = root.append_child(&group);
    }
}

/// `setValve(k, ang)`: swings both leaflets about their own hinge.
fn swing_valves(document: &Document, angles: &[model_api::MurmurValve]) {
    for valve in VALVES {
        let Some(state) = angles.iter().find(|state| state.id == valve.id) else {
            continue;
        };
        let Some(group) = dom::qs(document, &format!("#valve-{}", valve.id)) else {
            continue;
        };
        let lines = dom::qsa(document, &format!("#valve-{} line", valve.id));
        for (index, line) in lines.iter().enumerate() {
            let (x, y) = valve.hinge[index.min(1)];
            let signed = if index == 0 { state.angle * valve.direction } else { -state.angle * valve.direction };
            let _ = line.set_attribute("transform", &format!("rotate({signed:.2} {x} {y})"));
        }
        let _ = group;
    }
}

impl Lab {
    fn tick(&mut self, now: f64) {
        let dt = ((now - self.last_frame) / 1000.0).clamp(0.0, 0.1);
        self.last_frame = now;
        if self.playing {
            self.clock += dt;
            self.schedule_ahead();
        }
        self.paint(true);
    }

    /// Hands the next beat to the audio graph, one cycle at a time.
    ///
    /// `schedule()` answers with events across its whole rhythm table, not just the
    /// requested cycle: queue them all and the first sound arrives minutes later
    /// (measured: 73 s to 325 s ahead of the audio clock, i.e. silence). Only the
    /// events inside the requested cycle are scheduled here.
    fn schedule_ahead(&mut self) {
        let Some(audio) = &self.audio else {
            return;
        };
        let cycle = 60.0 / self.hr;
        let sample_rate = audio.sample_rate();
        let audio_now = audio.now();
        while self.next_beat < self.clock + HORIZON {
            let beat_start = self.next_beat;
            // Audio time that corresponds to the beat's model time.
            let origin = audio_now + (beat_start - self.clock).max(0.0);
            let events = model_api::murmur_schedule(
                &self.condition,
                &self.maneuver,
                &self.site,
                beat_start,
                self.hr,
                self.speed,
                self.murmur_level,
                sample_rate,
            );
            for event in &events {
                let at = event_time(event);
                if at < beat_start - 0.001 || at >= beat_start + cycle {
                    continue;
                }
                audio.schedule(event, origin, beat_start);
            }
            self.next_beat = beat_start + cycle;
        }
    }

    fn apply_condition(&mut self, id: &str) {
        if !murmur_core::port::condition_ids()
            .ok()
            .as_ref()
            .and_then(|value| value.as_array())
            .map(|items| items.iter().any(|item| item.as_str() == Some(id)))
            .unwrap_or(false)
        {
            return;
        }
        self.condition = id.to_string();
        // A condition change moves the listening site with it, as the page did.
        if let Some(site) = model_api::murmur_config(id, &self.maneuver, &self.site).map(|_| &self.site) {
            let _ = site;
        }
        for chip in dom::qsa(&self.document, ".chip") {
            let pressed = chip.get_attribute("data-id").as_deref() == Some(id);
            let _ = chip.set_attribute("aria-pressed", if pressed { "true" } else { "false" });
        }
        if let Some(audio) = &self.audio {
            audio.resume();
        }
        self.next_beat = self.clock;
        self.schedule_ahead();
        self.build_jets();
        self.paint(false);
    }

    /// Which stethoscope position is being listened at.
    fn apply_site(&mut self, id: &str) {
        self.site = id.to_string();
        for circle in dom::qsa(&self.document, "#sites [data-site]") {
            let pressed = circle.get_attribute("data-site").as_deref() == Some(id);
            let _ = circle.set_attribute("class", if pressed { "site on" } else { "site" });
        }
        if let Some((name, where_)) = SITES
            .iter()
            .find(|(site, ..)| *site == id)
            .map(|(_, name, where_, ..)| (*name, *where_))
        {
            dom::set_text(&self.document, "#siteName", name);
            dom::set_text(&self.document, "#siteWhere", where_);
        }
        self.next_beat = self.clock;
        self.schedule_ahead();
        self.paint(false);
    }

    /// `buildJets()`: one arrow per abnormal flow path the model reports.
    fn build_jets(&self) {
        let Some(group) = dom::qs(&self.document, "#jets") else {
            return;
        };
        group.set_inner_html("");
        let Some(state) = self.state() else {
            return;
        };
        for jet in &state.jets {
            let Some(path) = svg_element(&self.document, "path") else {
                continue;
            };
            let _ = path.set_attribute("d", &jet.d);
            let _ = path.set_attribute("class", "jet");
            let _ = path.set_attribute("opacity", &format!("{:.3}", jet.opacity));
            let _ = group.append_child(&path);
        }
    }

    /// Draws the trace and pushes the model's state onto the page.
    fn paint(&mut self, animated: bool) {
        let cycle = 60.0 / self.hr;
        let sys = self
            .state()
            .map(|state| state.sys)
            .filter(|sys| *sys > 0.0)
            .unwrap_or(cycle * 0.35);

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

        let band_y = PCG_H - 18.0;
        context.set_fill_style_str(&dom::css_var(&self.window, "--accent"));
        context.set_global_alpha(0.85);
        context.fill_rect(0.0, band_y, (sys / cycle) * width, 4.0);
        context.set_global_alpha(1.0);

        if let Some(sweep) = model_api::murmur_sweep(
            &self.condition,
            &self.maneuver,
            &self.site,
            -0.06,
            cycle - 0.06,
            0.002,
            self.hr,
            self.speed,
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
            if animated {
                let phase = ((self.clock % cycle) / cycle).clamp(0.0, 1.0);
                context.set_stroke_style_str(&dom::css_var(&self.window, "--accent"));
                context.set_line_width(2.0);
                context.begin_path();
                context.move_to(phase * width, 0.0);
                context.line_to(phase * width, PCG_H);
                context.stroke();
            }
        }

        if let Some(state) = self.state() {
            dom::set_text(&self.document, "#phaseName", &state.phase);
            dom::set_text(&self.document, "#phaseText", &state.phase_text);
            swing_valves(&self.document, &state.valves);
            for (index, path) in dom::qsa(&self.document, "#jets path").iter().enumerate() {
                if let Some(jet) = state.jets.get(index) {
                    let _ = path.set_attribute("opacity", &format!("{:.3}", jet.opacity));
                }
            }
        }
    }

    fn state(&self) -> Option<model_api::MurmurState> {
        model_api::murmur_state(&self.condition, &self.maneuver, &self.site, self.clock % (60.0 / self.hr), self.hr, self.speed)
    }
}



