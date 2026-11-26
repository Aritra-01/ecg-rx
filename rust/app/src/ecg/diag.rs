//! The conduction-system diagram: the scattered AF/VF dots, the condition's
//! static flags, and the per-frame glow that follows each impulse down the
//! tract, through the AV node and out along the bundles.

use wasm_bindgen::JsCast;
use web_sys::{Document, SvgElement};

use crate::conditions::{self, Condition};
use crate::dom;
use crate::ecg::shape::{self, Kind};
use crate::ecg::state::App;
use crate::model_api;

const SVG_NS: &str = "http://www.w3.org/2000/svg";

/// A `"1"` flag from the condition's diag table.
fn flag(cond: &Condition, key: &str) -> bool {
    cond.diag.iter().any(|(name, value)| *name == key && *value == "1")
}

/// An enum flag from the condition's diag table (`blockAt: "av"`, `inj: "ant"`).
fn value(cond: &Condition, key: &str) -> Option<&'static str> {
    cond.diag.iter().find(|(name, _)| *name == key).map(|(_, value)| *value)
}

fn set_opacity(document: &Document, selector: &str, opacity: f64) {
    if let Some(element) = dom::qs(document, selector) {
        if let Ok(svg) = element.dyn_into::<SvgElement>() {
            let _ = svg.style().set_property("opacity", &format!("{opacity:.2}"));
        }
    }
}

fn set_display(document: &Document, selector: &str, on: bool) {
    if let Some(element) = dom::qs(document, selector) {
        if let Ok(svg) = element.dyn_into::<SvgElement>() {
            let _ = svg.style().set_property("display", if on { "" } else { "none" });
        }
    }
}

fn set_coordinate(document: &Document, selector: &str, name: &str, value: f64) {
    if let Some(element) = dom::qs(document, selector) {
        let _ = element.set_attribute(name, &value.to_string());
    }
}

impl App {
    /// The page's `buildDots`: the two scatter fields, seeded once from the
    /// model's own generator so they land where the page put them.
    pub fn build_dots(&mut self) {
        let values = model_api::rng(3, 16 * 2 + 22 * 2);
        let mut cursor = 0usize;
        let mut next = || {
            let value = values.get(cursor).copied().unwrap_or(0.5);
            cursor += 1;
            value
        };
        if let Some(field) = dom::qs(&self.document, "#afDots") {
            for index in 0..16 {
                let cx = (if index % 2 == 0 { 100.0 } else { 200.0 }) + (next() - 0.5) * 70.0;
                let cy = 80.0 + (next() - 0.5) * 44.0;
                if let Ok(circle) = self.document.create_element_ns(Some(SVG_NS), "circle") {
                    let _ = circle.set_attribute("cx", &cx.to_string());
                    let _ = circle.set_attribute("cy", &cy.to_string());
                    let _ = circle.set_attribute("r", "3");
                    let _ = field.append_child(&circle);
                }
            }
        }
        if let Some(field) = dom::qs(&self.document, "#vfDots") {
            for _ in 0..22 {
                let cx = 150.0 + (next() - 0.5) * 150.0;
                let cy = 150.0 + next() * 80.0;
                if let Ok(circle) = self.document.create_element_ns(Some(SVG_NS), "circle") {
                    let _ = circle.set_attribute("cx", &cx.to_string());
                    let _ = circle.set_attribute("cy", &cy.to_string());
                    let _ = circle.set_attribute("r", "3.5");
                    let _ = field.append_child(&circle);
                }
            }
        }
    }

    /// The page's `setupDiag`: the static marks and the note under the diagram.
    pub fn setup_diag(&mut self) {
        let cond = self.cond;
        for (selector, key) in [
            ("#xAV", "xav"),
            ("#xRB", "xrb"),
            ("#xLB", "xlb"),
            ("#acc", "acc"),
            ("#ect", "ect"),
            ("#flLoop", "fl"),
            ("#flDot", "fl"),
            ("#reLoop", "re"),
            ("#reDot", "re"),
        ] {
            dom::toggle_class_all(&self.document, selector, "on", flag(cond, key));
        }
        let injured = value(cond, "inj");
        dom::toggle_class_all(&self.document, "#injAnt", "on", injured == Some("ant"));
        dom::toggle_class_all(&self.document, "#injInf", "on", injured == Some("inf"));
        dom::toggle_class_all(&self.document, "#injSub", "on", injured == Some("sub"));
        dom::toggle_class_all(&self.document, "#hbg", "peri", flag(cond, "peri"));
        dom::toggle_class_all(&self.document, "#venP", "lvh", flag(cond, "lvh"));
        set_display(&self.document, "#afDots", flag(cond, "af"));
        set_display(&self.document, "#vfDots", flag(cond, "vf"));
        dom::set_text(&self.document, "#condNote", &diag_note(cond));
    }

    /// The page's `updateDiag`: the glow opacities for one moment of the heart.
    pub fn update_diag(&mut self, t: f64) {
        let cond = self.cond;
        let mut atr = 0.0f64;
        let mut sa = 0.0f64;
        let mut av = 0.0f64;
        let mut his = 0.0f64;
        let mut ven = 0.0f64;
        let mut blk = 0.0f64;
        let mut ect = 0.0f64;
        let mut acc = 0.0f64;
        let block_at = value(cond, "blockAt");

        let first = self.rhythm.atrial_from(t - 0.5);
        let mut index = first;
        while index < self.rhythm.atrial.len() {
            let event = &self.rhythm.atrial[index];
            if event.t > t {
                break;
            }
            let dt = t - event.t;
            atr = atr.max(shape::pulse(dt, 0.12));
            sa = sa.max(shape::pulse(dt, 0.07));
            if event.c == 0.0 && block_at.is_some() {
                blk = blk.max(shape::pulse(dt - 0.13, 0.22));
            }
            index += 1;
        }

        let first = self.rhythm.ventricular_from(t - 0.5);
        let mut index = first;
        while index < self.rhythm.ventricular.len() {
            let beat = &self.rhythm.ventricular[index];
            if beat.t0 > t + 0.4 {
                break;
            }
            let dt = t - beat.t0;
            if beat.kind == Kind::Normal {
                if beat.pr > 0.0 {
                    if dt >= -beat.pr + 0.09 && dt < 0.01 {
                        av = av.max(0.85);
                    }
                } else {
                    av = av.max(shape::pulse(dt + 0.05, 0.06));
                }
                his = his.max(shape::pulse(dt + 0.015, 0.06));
                if flag(cond, "acc") {
                    acc = acc.max(shape::pulse(dt + 0.01, 0.07));
                }
            } else {
                ect = ect.max(shape::pulse(dt + 0.01, 0.1));
            }
            ven = ven.max(shape::pulse(dt, 0.14));
            index += 1;
        }

        let quiet_atria = flag(cond, "af") || flag(cond, "fl");
        let document = &self.document;
        set_opacity(document, "#gAtr", if quiet_atria { 0.0 } else { atr * 0.55 });
        set_opacity(document, "#gTract", if quiet_atria { 0.0 } else { atr * 0.9 });
        set_opacity(document, "#gSA", if quiet_atria { 0.0 } else { sa });
        set_opacity(document, "#gAV", av);
        set_opacity(document, "#gHis", his);
        set_opacity(document, "#gRB", if flag(cond, "xrb") { 0.0 } else { his });
        set_opacity(document, "#gLB", if flag(cond, "xlb") { 0.0 } else { his });
        set_opacity(document, "#gVen", if flag(cond, "vf") { 0.0 } else { ven * 0.55 });
        set_opacity(document, "#gEct", ect);
        set_opacity(document, "#gAcc", acc);
        set_opacity(document, "#gBlockAV", if block_at == Some("av") { blk } else { 0.0 });
        set_opacity(document, "#gBlockHis", if block_at == Some("his") { blk } else { 0.0 });

        if flag(cond, "fl") {
            let angle = std::f64::consts::TAU * t / 0.2;
            set_coordinate(document, "#flDot", "cx", 98.0 + 24.0 * angle.cos());
            set_coordinate(document, "#flDot", "cy", 84.0 + 24.0 * angle.sin());
            set_opacity(document, "#gAtr", 0.15);
        }
        if flag(cond, "re") {
            let angle = std::f64::consts::TAU * t / (60.0 / 180.0);
            set_coordinate(document, "#reDot", "cx", 150.0 + 16.0 * angle.cos());
            set_coordinate(document, "#reDot", "cy", 128.0 + 16.0 * angle.sin());
        }
        if flag(cond, "af") {
            for (index, circle) in dom::qsa(document, "#afDots circle").iter().enumerate() {
                let phase = t * (23.0 + index as f64 * 3.7) + index as f64 * 1.9;
                set_element_opacity(circle, (0.5 + 0.5 * phase.sin()) * 0.9);
            }
        }
        if flag(cond, "vf") {
            for (index, circle) in dom::qsa(document, "#vfDots circle").iter().enumerate() {
                let phase = t * (17.0 + index as f64 * 2.3) + index as f64 * 2.7;
                set_element_opacity(circle, (0.5 + 0.5 * phase.sin()) * 0.85);
            }
        }
    }
}

fn set_element_opacity(element: &web_sys::Element, opacity: f64) {
    if let Ok(svg) = element.clone().dyn_into::<SvgElement>() {
        let _ = svg.style().set_property("opacity", &opacity.to_string());
    }
}

/// The page's note under the diagram, chosen from the same flags.
fn diag_note(cond: &Condition) -> String {
    let note = |key: &str, text: &str| -> &'static str {
        if flag(cond, key) {
            text
        } else {
            ""
        }
    };
    let block_at = value(cond, "blockAt");
    let mut text = "The impulse starts at the SA node, crosses the atria, pauses at the AV node, then runs down the His bundle and bundle branches.";
    if block_at == Some("av") && !flag(cond, "xav") {
        text = "Watch the AV node: it flashes red when an impulse is blocked there.";
    }
    if block_at == Some("his") {
        text = "Watch below the AV node: it flashes red when an impulse is suddenly blocked in the His\u{2013}Purkinje system.";
    }
    if flag(cond, "xav") {
        text = "The AV node is completely blocked (red cross). The atria and an escape focus in the ventricle fire independently.";
    }
    if value(cond, "inj").is_some() {
        text = "The red area shows the injured or ischaemic region of the left ventricle.";
    }
    let ordered = [
        ("af", "Chaotic impulses fire all over the atria; the AV node passes some at random."),
        ("fl", "One large circuit spins around the right atrium about 300 times a minute."),
        ("re", "A tiny re\u{2011}entry loop inside the AV node drives each beat."),
        ("vf", "The ventricles quiver chaotically: no organised activation."),
        ("dead", "No electrical activity anywhere."),
        ("xrb", "The right bundle is blocked; the right ventricle activates late through muscle."),
        ("xlb", "The left bundle is blocked; the left ventricle activates late through muscle."),
        ("acc", "The dotted accessory pathway lets the impulse bypass the AV node."),
        ("peri", "The dashed red outline marks the inflamed pericardium."),
        ("lvh", "The thick red wall represents a hypertrophied left ventricle."),
    ];
    for (key, message) in ordered {
        let chosen = note(key, message);
        if !chosen.is_empty() {
            text = chosen;
        }
    }
    if flag(cond, "ect") && !flag(cond, "xav") {
        text = "The red ring marks an ectopic ventricular focus that fires on its own.";
    }
    if cond.id == "avb1" {
        text = "The AV node holds each impulse for longer than normal, so it stays lit longer.";
    }
    text.to_string()
}
