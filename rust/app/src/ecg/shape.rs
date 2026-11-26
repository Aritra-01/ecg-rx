//! The model's per-condition tables, parsed once per condition switch.
//!
//! The waveform values themselves come from the façade's `sample`; this module
//! only keeps what the beat strip reads back — the ST height, the delta and U
//! waves, the T-wave widths — plus the rhythm's event lists, which drive the
//! conduction diagram, the beep and the beat's choice of complex.

use serde_json::Value;

use crate::model_api;

/// One atrial event: when it fired, and whether it conducted (`1`) or was
/// blocked (`0`).
pub struct Atrial {
    pub t: f64,
    pub c: f64,
}

/// One ventricular complex.
pub struct Beat {
    pub t0: f64,
    pub kind: Kind,
    pub pr: f64,
    pub qt: f64,
    pub d: f64,
    pub amp: f64,
}

/// The kinds of ventricular complex the model emits.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Normal,
    Pvc,
    Escape,
    Vt,
    Tdp,
}

impl Kind {
    fn parse(name: &str) -> Kind {
        match name {
            "pvc" => Kind::Pvc,
            "esc" => Kind::Escape,
            "vt" => Kind::Vt,
            "tdp" => Kind::Tdp,
            _ => Kind::Normal,
        }
    }
}

/// The rhythm generator's output for one condition.
pub struct Rhythm {
    pub kind: String,
    pub atrial: Vec<Atrial>,
    pub ventricular: Vec<Beat>,
    pub has_baseline: bool,
}

impl Rhythm {
    /// The page's `lb(arr, x, 't')`: first atrial event at or after `x`.
    pub fn atrial_from(&self, x: f64) -> usize {
        let mut lo = 0usize;
        let mut hi = self.atrial.len();
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.atrial[mid].t < x {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        lo
    }

    /// The page's `lb(arr, x, 't0')`: first ventricular beat at or after `x`.
    pub fn ventricular_from(&self, x: f64) -> usize {
        let mut lo = 0usize;
        let mut hi = self.ventricular.len();
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.ventricular[mid].t0 < x {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        lo
    }
}

/// The few morphology fields the beat strip labels.
pub struct Shape {
    pub st: f64,
    pub delta: Option<f64>,
    pub u: Option<f64>,
    pub tw1: Option<f64>,
    pub tw2: Option<f64>,
}

/// Both morphology tables, in `leads()` order.
pub struct Shapes {
    morph: Vec<Shape>,
    vent: Vec<Shape>,
}

impl Shapes {
    /// `MORPH[lead]` for a conducted beat, `VM[lead]` for a wide one.
    pub fn shape(&self, lead: &str, wide: bool) -> &Shape {
        let index = model_api::leads().iter().position(|name| *name == lead).unwrap_or(0);
        if wide {
            &self.vent[index]
        } else {
            &self.morph[index]
        }
    }
}

/// Reads the rhythm table for `cond`.
pub fn rhythm(cond: &str) -> Rhythm {
    let json = model_api::rhythm_json(cond);
    let kind = json
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let atrial = json
        .get("atrial")
        .and_then(Value::as_array)
        .map(|events| {
            events
                .iter()
                .map(|event| Atrial {
                    t: event.get("t").and_then(Value::as_f64).unwrap_or_default(),
                    c: event.get("c").and_then(Value::as_f64).unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default();
    let ventricular = json
        .get("ventricular")
        .and_then(Value::as_array)
        .map(|events| {
            events
                .iter()
                .map(|event| {
                    let kind = event.get("kind").and_then(Value::as_str).unwrap_or("n");
                    Beat {
                        t0: event.get("t0").and_then(Value::as_f64).unwrap_or_default(),
                        kind: Kind::parse(kind),
                        pr: event.get("pr").and_then(Value::as_f64).unwrap_or_default(),
                        qt: event.get("qt").and_then(Value::as_f64).unwrap_or_default(),
                        d: event.get("D").and_then(Value::as_f64).unwrap_or_default(),
                        amp: event.get("amp").and_then(Value::as_f64).unwrap_or_default(),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let has_baseline = json
        .get("hasBaseline")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    Rhythm {
        kind,
        atrial,
        ventricular,
        has_baseline,
    }
}

/// Reads both morphology tables for `cond`.
pub fn shapes(cond: &str) -> Shapes {
    let json = model_api::morphology_json(cond);
    Shapes {
        morph: table(json.get("morphology")),
        vent: table(json.get("ventricular")),
    }
}

fn table(value: Option<&Value>) -> Vec<Shape> {
    model_api::leads()
        .iter()
        .map(|lead| {
            let entry = value.and_then(|table| table.get(*lead));
            let number = |key: &str| entry.and_then(|lead| lead.get(key)).and_then(Value::as_f64);
            Shape {
                st: number("st").unwrap_or(0.0),
                delta: number("delta"),
                u: number("u"),
                tw1: number("tw1"),
                tw2: number("tw2"),
            }
        })
        .collect()
}

/// The page's `pulse`: a flash that fades over `dur` seconds from `dt`.
pub fn pulse(dt: f64, dur: f64) -> f64 {
    if dt >= 0.0 && dt < dur {
        1.0 - 0.6 * dt / dur
    } else {
        0.0
    }
}
