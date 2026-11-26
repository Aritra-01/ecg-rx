//! The heart drawing: valve glyphs, jets, listening spots and blood dots.
//!
//! Everything acoustic — which valve is stiff, how far it opens, how opaque a jet
//! is, which way blood is allowed to run — comes from `murmur_state()`. This file
//! only owns the geometry the page keeps in its own markup: where a leaflet is
//! hinged, where a listening spot sits on the chest map, and the path each dot
//! follows.

use js_sys::Reflect;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element, KeyboardEvent};

use crate::dom;
use crate::model_api::{MurmurFlow, MurmurState};
use crate::murmur::data;

const NS: &str = "http://www.w3.org/2000/svg";

/// An SVG element — `document.createElementNS(NS, tag)`.
fn svg(document: &Document, tag: &str) -> Option<Element> {
    document.create_element_ns(Some(NS), tag).ok()
}

/// Calls a method on an element by name. The SVG geometry methods
/// (`getTotalLength`, `getPointAtLength`) have no `web-sys` binding, and the dots
/// need the browser's own arc-length maths, so they are reached by reflection.
fn call(element: &Element, name: &str, args: &[JsValue]) -> Option<JsValue> {
    let method = Reflect::get(element.as_ref(), &JsValue::from_str(name)).ok()?;
    let method = method.dyn_into::<js_sys::Function>().ok()?;
    let list = js_sys::Array::new();
    for argument in args {
        list.push(argument);
    }
    method.apply(element.as_ref(), &list).ok()
}

fn path_length(element: &Element) -> f64 {
    call(element, "getTotalLength", &[]).and_then(|value| value.as_f64()).unwrap_or(0.0)
}

fn point_at(element: &Element, length: f64) -> (f64, f64) {
    let point = match call(element, "getPointAtLength", &[JsValue::from_f64(length)]) {
        Some(point) => point,
        None => return (0.0, 0.0),
    };
    let x = Reflect::get(&point, &JsValue::from_str("x"))
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0);
    let y = Reflect::get(&point, &JsValue::from_str("y"))
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0);
    (x, y)
}

/// One valve's two leaflets, in the model's valve order.
pub struct Glyph {
    pub id: &'static str,
    pub leaves: Vec<Element>,
}

/// One blood dot riding a flow lane.
struct Dot {
    lane: usize,
    path: usize,
    length: f64,
    s: f64,
    el: Element,
}

pub struct Heart {
    document: Document,
    glyphs: Vec<Glyph>,
    jets_root: Option<Element>,
    jets: Vec<Element>,
    jet_key: String,
    flow_paths: Vec<Element>,
    dots: Vec<Dot>,
    pub flow_on: bool,
}

impl Heart {
    /// Builds the pieces the page's skeleton leaves empty: `#valves`, `#sites`
    /// and `#flow`. `#jets` is rebuilt whenever the condition's jets change.
    pub fn new(document: &Document, flow_on: bool) -> Heart {
        let mut heart = Heart {
            document: document.clone(),
            glyphs: Vec::new(),
            jets_root: dom::qs(document, "#jets"),
            jets: Vec::new(),
            jet_key: "\u{0}unset".to_string(),
            flow_paths: Vec::new(),
            dots: Vec::new(),
            flow_on,
        };
        heart.build_valves();
        heart.build_sites();
        heart.build_flow();
        heart.set_flow(flow_on);
        heart
    }

    // ------------------------------------------------------------- valves

    fn build_valves(&mut self) {
        let root = match dom::qs(&self.document, "#valves") {
            Some(root) => root,
            None => return,
        };
        for valve in data::VALVES.iter() {
            let group = match svg(&self.document, "g") {
                Some(group) => group,
                None => continue,
            };
            let mut leaves = Vec::with_capacity(2);
            for (index, (x, y)) in valve.h.iter().enumerate() {
                let leaf = match svg(&self.document, "line") {
                    Some(leaf) => leaf,
                    None => continue,
                };
                let _ = leaf.set_attribute("x1", &num(*x));
                let _ = leaf.set_attribute("y1", &num(*y));
                let _ = leaf.set_attribute(
                    "x2",
                    &num(if index == 0 { x + valve.length } else { x - valve.length }),
                );
                let _ = leaf.set_attribute("y2", &num(*y));
                let _ = leaf.set_attribute("class", "leaf");
                let _ = group.append_child(&leaf);
                leaves.push(leaf);
            }
            for (x, y) in valve.h.iter() {
                let nub = match svg(&self.document, "circle") {
                    Some(nub) => nub,
                    None => continue,
                };
                let _ = nub.set_attribute("cx", &num(*x));
                let _ = nub.set_attribute("cy", &num(*y));
                let _ = nub.set_attribute("r", if valve.av { "4" } else { "2.5" });
                let _ = nub.set_attribute("class", "nub");
                let _ = group.append_child(&nub);
            }
            let _ = root.append_child(&group);
            self.glyphs.push(Glyph {
                id: valve.id,
                leaves,
            });
        }
    }

    /// `setValve(k, ang)` — each leaflet rotates about its own hinge.
    fn set_valve(&self, id: &str, angle: f64) {
        let glyph = match self.glyphs.iter().find(|glyph| glyph.id == id) {
            Some(glyph) => glyph,
            None => return,
        };
        let valve = match data::VALVES.iter().find(|valve| valve.id == id) {
            Some(valve) => valve,
            None => return,
        };
        if glyph.leaves.len() < 2 {
            return;
        }
        let signed = angle * valve.dir;
        let _ = glyph.leaves[0].set_attribute(
            "transform",
            &format!("rotate({:.2} {} {})", signed, valve.h[0].0, valve.h[0].1),
        );
        let _ = glyph.leaves[1].set_attribute(
            "transform",
            &format!("rotate({:.2} {} {})", -signed, valve.h[1].0, valve.h[1].1),
        );
    }

    /// Every leaflet of a valve, so the `calc` (stiff valve) class can follow the
    /// condition's stenosis.
    pub fn mark_calc(&self, id: &str, on: bool) {
        if let Some(glyph) = self.glyphs.iter().find(|glyph| glyph.id == id) {
            for leaf in &glyph.leaves {
                let _ = leaf.class_list().toggle_with_force("calc", on);
            }
        }
    }

    // --------------------------------------------------------------- jets

    /// `buildJets()`: one path per jet of the current condition, redrawn only
    /// when the paths themselves change.
    fn build_jets(&mut self, jets: &[crate::model_api::MurmurJet]) {
        let key = jets
            .iter()
            .map(|jet| jet.d.as_str())
            .collect::<Vec<_>>()
            .join("|");
        if key == self.jet_key {
            return;
        }
        self.jet_key = key;
        let root = match &self.jets_root {
            Some(root) => root,
            None => return,
        };
        root.set_inner_html("");
        self.jets.clear();
        for jet in jets {
            let path = match svg(&self.document, "path") {
                Some(path) => path,
                None => continue,
            };
            let _ = path.set_attribute("d", &jet.d);
            let _ = path.set_attribute("class", "jet");
            let _ = path.set_attribute("marker-end", "url(#ah)");
            let _ = root.append_child(&path);
            self.jets.push(path);
        }
    }

    // ---------------------------------------------------------------- chest

    fn build_sites(&mut self) {
        let root = match dom::qs(&self.document, "#sites") {
            Some(root) => root,
            None => return,
        };
        for site in data::SITES.iter() {
            let group = match svg(&self.document, "g") {
                Some(group) => group,
                None => continue,
            };
            let _ = group.set_attribute("class", "site");
            let _ = group.set_attribute("data-k", site.id);
            let _ = group.set_attribute("tabindex", "0");
            let _ = group.set_attribute("role", "button");
            let _ = group.set_attribute("aria-label", site.name);
            group.set_inner_html(&format!(
                "<circle cx=\"{}\" cy=\"{}\" r=\"10\"/><text x=\"{}\" y=\"{}\">{}</text>",
                num(site.x),
                num(site.y),
                num(site.x),
                num(site.y + 3.5),
                site.id
            ));

            let id = site.id;
            dom::on_click(&group, move || crate::murmur::app::pick_site(id));
            let keys = wasm_bindgen::closure::Closure::<dyn FnMut(KeyboardEvent)>::new(
                move |event: KeyboardEvent| {
                    if event.key() == "Enter" || event.key() == " " {
                        event.prevent_default();
                        crate::murmur::app::pick_site(id);
                    }
                },
            );
            let _ = group.add_event_listener_with_callback("keydown", keys.as_ref().unchecked_ref());
            keys.forget();

            let _ = root.append_child(&group);
        }
    }

    // ----------------------------------------------------------------- flow

    fn build_flow(&mut self) {
        let root = match dom::qs(&self.document, "#flow") {
            Some(root) => root,
            None => return,
        };
        for (lane_index, lane) in data::FLOW.iter().enumerate() {
            let path = match svg(&self.document, "path") {
                Some(path) => path,
                None => continue,
            };
            let _ = path.set_attribute("d", lane.d);
            let _ = path.set_attribute("class", "fpath");
            let _ = root.append_child(&path);
            let length = path_length(&path);
            self.flow_paths.push(path);
            let path_index = self.flow_paths.len() - 1;
            for index in 0..lane.dots {
                let dot = match svg(&self.document, "circle") {
                    Some(dot) => dot,
                    None => continue,
                };
                let _ = dot.set_attribute("r", "3.4");
                let _ = dot.set_attribute("class", &format!("fdot {}", lane.class));
                let _ = root.append_child(&dot);
                self.dots.push(Dot {
                    lane: lane_index,
                    path: path_index,
                    length,
                    s: index as f64 / lane.dots as f64,
                    el: dot,
                });
            }
        }
    }

    /// `setFlow(on)`: the lane dots and the toggle button.
    pub fn set_flow(&mut self, on: bool) {
        self.flow_on = on;
        if let Some(root) = dom::qs(&self.document, "#flow") {
            let _ = root.set_attribute("style", if on { "display:" } else { "display:none" });
        }
        if let Some(button) = dom::qs(&self.document, "#flowbtn") {
            let _ = button.set_attribute("aria-pressed", if on { "true" } else { "false" });
            button.set_text_content(Some(if on { "Blood flow on" } else { "Blood flow off" }));
        }
    }

    /// One frame of `updateFlow(dt)`. The gates are the model's own (`flow`), so a
    /// dot only runs while the valve it belongs to is actually open.
    pub fn update_flow(&mut self, dt: f64, speed: f64, flow: &MurmurFlow) {
        if !self.flow_on {
            return;
        }
        for dot in self.dots.iter_mut() {
            let gate = match data::FLOW.get(dot.lane).map(|lane| lane.gate) {
                Some(gate) => gate_of(gate, flow),
                None => 0.0,
            };
            if dot.length > 0.0 {
                dot.s += dt * 150.0 * speed * gate / dot.length;
            }
            if dot.s >= 1.0 {
                dot.s -= 1.0;
            }
            let path = match self.flow_paths.get(dot.path) {
                Some(path) => path,
                None => continue,
            };
            let (x, y) = point_at(path, dot.s * dot.length);
            let _ = dot.el.set_attribute("cx", &format!("{:.1}", x));
            let _ = dot.el.set_attribute("cy", &format!("{:.1}", y));
            let opacity = (dot.s * 5.0).min((1.0 - dot.s) * 5.0).min(0.9);
            let _ = dot
                .el
                .set_attribute("style", &format!("opacity:{:.2}", opacity.max(0.0)));
        }
    }

    // --------------------------------------------------------------- frame

    /// `updateHeart(p)`: chamber sizes, valve angles and jet opacities.
    pub fn apply(&mut self, state: &MurmurState) {
        let ventricle = state.ventricle_scale;
        if let Some(vents) = dom::qs(&self.document, "#vents") {
            let _ = vents.set_attribute(
                "transform",
                &format!(
                    "translate(200 240) scale({:.4} {:.4}) translate(-200 -240)",
                    ventricle,
                    1.0 - (1.0 - ventricle) * 1.5
                ),
            );
        }
        let atrium = state.atrium_scale;
        if let Some(atria) = dom::qs(&self.document, "#atria") {
            let _ = atria.set_attribute(
                "transform",
                &format!(
                    "translate(200 215) scale({:.4} {:.4}) translate(-200 -215)",
                    atrium, atrium
                ),
            );
        }
        for valve in &state.valves {
            self.set_valve(&valve.id, valve.angle);
        }
        self.build_jets(&state.jets);
        for (element, jet) in self.jets.iter().zip(state.jets.iter()) {
            let _ = element.set_attribute("style", &format!("opacity:{:.3}", jet.opacity));
        }
    }

    /// `updateChest()`: the selected and best listening spots, the radiation
    /// arrows, and the three lines beside the chest map.
    pub fn update_chest(&self, cond: &data::Cond, site: &str, loud: &str) {
        for element in dom::qsa(&self.document, ".site") {
            let key = element.get_attribute("data-k").unwrap_or_default();
            let _ = element.class_list().toggle_with_force("sel", key == site);
            let _ = element.class_list().toggle_with_force("best", key == cond.best);
        }
        for arrow in data::RADIATION.iter() {
            let on = cond.radiation.contains(arrow);
            dom::toggle_class_all(&self.document, &format!("#r-{arrow}"), "on", on);
            dom::toggle_class_all(&self.document, &format!("#t-{arrow}"), "on", on);
        }
        if let Some(spot) = data::site(site) {
            dom::set_text(&self.document, "#siteName", &format!("Listening at: {}", spot.name));
            dom::set_text(&self.document, "#siteWhere", spot.where_);
        }
        dom::set_text(&self.document, "#siteLoud", loud);
    }

    /// Speed changes retime the page's jet shimmer (`--jd` on `#jets`).
    pub fn set_jet_speed(&self, speed: f64) {
        if let Some(root) = &self.jets_root {
            if speed > 0.0 {
                let _ = root.set_attribute("style", &format!("--jd:{}s", 0.45 / speed));
            }
        }
    }
}

/// `gate(g)` — read off the model's four flow gates.
fn gate_of(gate: &str, flow: &MurmurFlow) -> f64 {
    match gate {
        "in" => flow.inflow,
        "av" => flow.av,
        "sl" => flow.sl,
        _ => flow.sl_a,
    }
}

/// A coordinate as the page writes it: whole numbers stay whole.
fn num(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{}", value as i64)
    } else {
        format!("{}", value)
    }
}
