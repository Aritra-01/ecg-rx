//! The one door between the labs and the model crates.
//!
//! The model crate speaks in its own types (a `Num` wrapper, per-lead tables whose
//! fields are private). Everything above this file deals in `f64` and `&str`, so a
//! change inside the port cannot ripple through the drawing code.

use serde_json::{json, Value};

/// Lead names, in the page's order.
pub fn leads() -> Vec<&'static str> {
    model_core::port::lead_ids()
}

/// Condition ids, in the page's order.
pub fn conditions() -> Vec<&'static str> {
    model_core::port::condition_ids()
}

/// `sig(lead, t)` for every time given, after binding one condition.
///
/// An unknown condition or lead yields an empty series: the page never asks for
/// one, and a failed draw is better than a panic in a browser tab.
pub fn sample(cond: &str, lead: &str, times: &[f64]) -> Vec<f64> {
    call(
        model_core::port::sample_series(Value::from(cond), Value::from(lead), Value::from(times.to_vec())),
    )
}

/// The rhythm's baseline contribution alone (flutter waves, fibrillation noise,
/// the flat line of asystole), for the rhythms that have one.
pub fn baseline(cond: &str, lead: &str, times: &[f64]) -> Vec<f64> {
    call(
        model_core::port::baseline_series(Value::from(cond), Value::from(lead), Value::from(times.to_vec())),
    )
}

/// Whether a condition has a baseline at all â€” the conductor uses it to decide
/// whether to hide the atrial dots.
pub fn rhythm_summary(cond: &str) -> Option<RhythmSummary> {
    let value = model_core::port::rhythm(Value::from(cond)).ok()?;
    let json = serde_json::to_value(value).ok()?;
    Some(RhythmSummary {
        kind: json.get("type").and_then(Value::as_str).unwrap_or_default().to_string(),
        atrial: json
            .get("atrial")
            .and_then(Value::as_array)
            .map(|events| events.iter().filter_map(|e| e.get("t").and_then(Value::as_f64)).collect())
            .unwrap_or_default(),
        ventricular: json
            .get("ventricular")
            .and_then(Value::as_array)
            .map(|events| events.iter().filter_map(|e| e.get("t0").and_then(Value::as_f64)).collect())
            .unwrap_or_default(),
        has_baseline: json.get("hasBaseline").and_then(Value::as_bool).unwrap_or(false),
    })
}

/// What the page's own `rhythm(condId)` answers, in plain numbers.
pub struct RhythmSummary {
    pub kind: String,
    pub atrial: Vec<f64>,
    pub ventricular: Vec<f64>,
    pub has_baseline: bool,
}

fn call(result: Result<Vec<model_core::port::Num>, String>) -> Vec<f64> {
    match result {
        Ok(values) => match serde_json::to_value(values) {
            Ok(Value::Array(items)) => items.iter().filter_map(Value::as_f64).collect(),
            _ => Vec::new(),
        },
        Err(_) => Vec::new(),
    }
}

/// JSON for the parts of the page that need a whole table at once (the 12-lead
/// grid draws from `morphology`, which carries optional fields).
pub fn morphology_json(cond: &str) -> Value {
    model_core::port::morphology(Value::from(cond))
        .ok()
        .and_then(|value| serde_json::to_value(value).ok())
        .unwrap_or_else(|| json!({}))
}

/// The page's own `rhythm(condId)`, whole: `{type, atrial:[{t,c}],
/// ventricular:[{t0,kind,pr,qt,D,amp}], hasBaseline}`.
///
/// The conduction diagram and the beat strip need the per-event fields (PR and
/// QT brackets, `kind` for "Wide QRS", Torsades amplitude), so this passes the
/// model's table through untouched rather than projecting it.
pub fn rhythm_json(cond: &str) -> Value {
    model_core::port::rhythm(Value::from(cond))
        .ok()
        .and_then(|value| serde_json::to_value(value).ok())
        .unwrap_or_else(|| json!({}))
}

/// The page's mulberry32, for the scattered AF/VF dot fields (`rng(3)` there).
/// Seeded identically, so the dots land in the same places.
pub fn rng(seed: i64, count: usize) -> Vec<f64> {
    // `rng_values` is infallible in the port (the JS loop it mirrors never throws),
    // so it needs no Result wrapper of its own.
    let values = model_core::port::rng_values(Value::from(seed), Value::from(count as u64));
    match serde_json::to_value(values) {
        Ok(Value::Array(items)) => items.iter().filter_map(Value::as_f64).collect(),
        _ => Vec::new(),
    }
}

// ------------------------------------------------------------------ murmur lab
//
// The phonocardiogram lab's half of the model door. `murmur-core.mjs` keeps the
// acoustic decisions (which valves move, how loud, when) and this file turns the
// JSON it answers with into plain structs, so `murmur.rs` never touches a
// `Value`. Every function tolerates a missing field: a page whose markup drifted
// should draw something dull, not throw.

/// One of the extra sounds a condition adds (ejection click, opening snap, S3,
/// S4), as `computeE()` reports it.
pub struct MurmurExtra {
    pub kind: String,
    pub p: f64,
    pub g: f64,
    pub insp: Option<f64>,
}

/// One murmur voice: its envelope points, its noise band and its site gain.
pub struct MurmurVoice {
    pub pts: Vec<(f64, f64)>,
    pub f: f64,
    pub q: f64,
    pub g: f64,
    pub am: Option<(f64, f64)>,
    pub gain: f64,
    pub sites: Vec<(String, f64)>,
}

/// `computeE()`, the acoustic config for one condition / maneuver / site.
pub struct MurmurConfig {
    pub s1g: f64,
    pub a2g: f64,
    pub p2g: f64,
    pub split: f64,
    pub extras: Vec<MurmurExtra>,
    pub murmurs: Vec<MurmurVoice>,
    pub man_mul: f64,
    pub shift: f64,
}

/// One valve's angle at the current phase.
pub struct MurmurValve {
    pub id: String,
    pub state: String,
    pub angle: f64,
}

/// One jet path and how strongly it flows.
pub struct MurmurJet {
    pub d: String,
    pub opacity: f64,
}

/// A murmur's envelope value and gain at the current phase.
pub struct MurmurEnvelope {
    pub env: f64,
    pub gain: f64,
}

/// The four blood-flow gates at the current phase.
pub struct MurmurFlow {
    pub inflow: f64,
    pub av: f64,
    pub sl: f64,
    pub sl_a: f64,
}

/// `state()`: everything the heart, the phase caption and the flow dots need.
pub struct MurmurState {
    pub start: f64,
    pub t: f64,
    pub sys: f64,
    pub p: f64,
    pub phase: String,
    pub phase_text: String,
    pub ventricle_scale: f64,
    pub atrium_scale: f64,
    pub click_p: f64,
    pub valves: Vec<MurmurValve>,
    pub jets: Vec<MurmurJet>,
    pub murmurs: Vec<MurmurEnvelope>,
    pub extras: Vec<MurmurExtra>,
    pub flow: MurmurFlow,
    pub man_mul: f64,
    pub shift: f64,
}

/// `envelopeSeries()`, sampled at one point per phonocardiogram column: the
/// murmur envelopes over the drawn heartbeat, plus each voice's gain.
pub struct MurmurSweep {
    pub gains: Vec<f64>,
    pub samples: Vec<Vec<f64>>,
}

/// A gain envelope: set at `set`, ramp to an absolute target `attack` seconds
/// later, then fall to `release` at `end` seconds after the onset.
pub struct MurmurTone {
    pub set: f64,
    pub attack: f64,
    pub peak: f64,
    pub release: f64,
    pub end: f64,
}

/// A filtered noise burst inside a thump or a click.
pub struct MurmurNoise {
    pub filter: String,
    pub freq: f64,
    pub q: f64,
    pub set: f64,
    pub attack: f64,
    pub peak: f64,
    pub release: f64,
    pub end: f64,
}

/// One swept partial of a thump.
pub struct MurmurPartial {
    pub freq: f64,
    pub start: f64,
    pub gain: f64,
}

/// The amplitude modulation a mitral rumble carries.
pub struct MurmurAm {
    pub rate: f64,
    pub depth: f64,
    pub gain: f64,
    pub start: f64,
    pub stop: f64,
}

/// One scheduled sound. `schedule()` hands these over as data; the audio module
/// only has to wire nodes for them.
pub enum MurmurEvent {
    Thump {
        time: f64,
        dur: f64,
        partials: Vec<MurmurPartial>,
        tone: MurmurTone,
        noise: MurmurNoise,
        stop: f64,
    },
    Click {
        time: f64,
        tone: MurmurTone,
        noise: MurmurNoise,
        stop: f64,
    },
    Murmur {
        start: f64,
        stop: f64,
        f: f64,
        q: f64,
        envelope: Vec<(f64, f64)>,
        am: Option<MurmurAm>,
    },
}

fn murmur_f64(value: &Value, key: &str) -> f64 {
    value.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

fn murmur_text(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn murmur_list<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value.get(key).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

fn murmur_call(result: Result<Value, String>) -> Option<Value> {
    result.ok()
}

/// The extras of a config or frame, in the model's order.
fn murmur_extras(value: &Value) -> Vec<MurmurExtra> {
    murmur_list(value, "extras")
        .iter()
        .map(|extra| MurmurExtra {
            kind: murmur_text(extra, "type"),
            p: murmur_f64(extra, "p"),
            g: murmur_f64(extra, "g"),
            insp: extra.get("insp").and_then(Value::as_f64),
        })
        .collect()
}

/// The murmur voices of a config, with their envelope points and site tables.
fn murmur_voices(value: &Value) -> Vec<MurmurVoice> {
    murmur_list(value, "murmurs")
        .iter()
        .map(|voice| {
            let pts = voice
                .get("pts")
                .and_then(Value::as_array)
                .map(|points| {
                    points
                        .iter()
                        .filter_map(|point| {
                            let pair = point.as_array()?;
                            Some((pair.first()?.as_f64()?, pair.get(1)?.as_f64()?))
                        })
                        .collect()
                })
                .unwrap_or_default();
            let sites = voice
                .get("sites")
                .and_then(Value::as_object)
                .map(|table| {
                    table
                        .iter()
                        .filter_map(|(key, weight)| Some((key.clone(), weight.as_f64()?)))
                        .collect()
                })
                .unwrap_or_default();
            let am = voice.get("am").and_then(Value::as_array).and_then(|pair| {
                Some((pair.first()?.as_f64()?, pair.get(1)?.as_f64()?))
            });
            MurmurVoice {
                pts,
                f: murmur_f64(voice, "f"),
                q: murmur_f64(voice, "q"),
                g: murmur_f64(voice, "g"),
                am,
                gain: murmur_f64(voice, "gain"),
                sites,
            }
        })
        .collect()
}

/// `config(cond, man, site)` â€” the acoustic config the phonocardiogram draws.
pub fn murmur_config(cond: &str, man: &str, site: &str) -> Option<MurmurConfig> {
    let value = murmur_call(murmur_core::port::config(
        Value::from(cond),
        Value::from(man),
        Value::from(site),
    ))?;
    Some(MurmurConfig {
        s1g: murmur_f64(&value, "s1g"),
        a2g: murmur_f64(&value, "a2g"),
        p2g: murmur_f64(&value, "p2g"),
        split: murmur_f64(&value, "split"),
        extras: murmur_extras(&value),
        murmurs: murmur_voices(&value),
        man_mul: murmur_f64(&value, "manMul"),
        shift: murmur_f64(&value, "shift"),
    })
}

/// The valves of a frame, in `valveIds()` order.
fn murmur_valves(value: &Value) -> Vec<MurmurValve> {
    let table = match value.get("valves").and_then(Value::as_object) {
        Some(table) => table,
        None => return Vec::new(),
    };
    murmur_core::port::valve_ids()
        .ok()
        .and_then(|ids| ids.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|id| {
            let id = id.as_str()?;
            let valve = table.get(id)?;
            Some(MurmurValve {
                id: id.to_string(),
                state: murmur_text(valve, "state"),
                angle: murmur_f64(valve, "angle"),
            })
        })
        .collect()
}

fn murmur_jets(value: &Value) -> Vec<MurmurJet> {
    murmur_list(value, "jets")
        .iter()
        .map(|jet| MurmurJet {
            d: murmur_text(jet, "d"),
            opacity: murmur_f64(jet, "opacity"),
        })
        .collect()
}

fn murmur_envelopes(value: &Value) -> Vec<MurmurEnvelope> {
    murmur_list(value, "murmurs")
        .iter()
        .map(|murmur| MurmurEnvelope {
            env: murmur_f64(murmur, "env"),
            gain: murmur_f64(murmur, "gain"),
        })
        .collect()
}

/// `state(cond, man, site, t, hr, speed)` â€” the per-frame heart and flow state.
pub fn murmur_state(cond: &str, man: &str, site: &str, t: f64, hr: f64, speed: f64) -> Option<MurmurState> {
    let value = murmur_call(murmur_core::port::state(
        Value::from(cond),
        Value::from(man),
        Value::from(site),
        Value::from(t),
        Value::from(hr),
        Value::from(speed),
    ))?;
    let flow = value.get("flow");
    let gate = |key: &str| flow.map(|flow| murmur_f64(flow, key)).unwrap_or(0.0);
    Some(MurmurState {
        start: murmur_f64(&value, "cycleStart"),
        t,
        sys: murmur_f64(&value, "sys"),
        p: murmur_f64(&value, "p"),
        phase: murmur_text(&value, "phase"),
        phase_text: murmur_text(&value, "phaseText"),
        ventricle_scale: murmur_f64(&value, "ventricleScale"),
        atrium_scale: murmur_f64(&value, "atriumScale"),
        click_p: murmur_f64(&value, "clickP"),
        valves: murmur_valves(&value),
        jets: murmur_jets(&value),
        murmurs: murmur_envelopes(&value),
        extras: murmur_extras(&value),
        flow: MurmurFlow {
            inflow: gate("in"),
            av: gate("av"),
            sl: gate("sl"),
            sl_a: gate("slA"),
        },
        man_mul: murmur_f64(&value, "manMul"),
        shift: murmur_f64(&value, "shift"),
    })
}

/// `envelopeSeries()` over the drawn heartbeat: one envelope value per murmur
/// per column, so the trace and its fill are the model's own numbers.
pub fn murmur_sweep(
    cond: &str,
    man: &str,
    site: &str,
    t0: f64,
    t1: f64,
    step: f64,
    hr: f64,
    speed: f64,
) -> Option<MurmurSweep> {
    let value = murmur_call(murmur_core::port::envelope_series(
        Value::from(cond),
        Value::from(man),
        Value::from(site),
        Value::from(t0),
        Value::from(t1),
        Value::from(step),
        Value::from(hr),
        Value::from(speed),
    ))?;
    let gains = murmur_list(&value, "murmurs")
        .iter()
        .map(|murmur| murmur_f64(murmur, "gain"))
        .collect();
    let samples = murmur_list(&value, "samples")
        .iter()
        .map(|sample| {
            sample
                .get("env")
                .and_then(Value::as_array)
                .map(|env| env.iter().filter_map(Value::as_f64).collect())
                .unwrap_or_default()
        })
        .collect();
    Some(MurmurSweep { gains, samples })
}

fn murmur_tone(value: &Value, key: &str) -> MurmurTone {
    let tone = value.get(key);
    MurmurTone {
        set: tone.map(|tone| murmur_f64(tone, "set")).unwrap_or(0.0),
        attack: tone.map(|tone| murmur_f64(tone, "attack")).unwrap_or(0.0),
        peak: tone.map(|tone| murmur_f64(tone, "peak")).unwrap_or(0.0),
        release: tone.map(|tone| murmur_f64(tone, "release")).unwrap_or(0.0),
        end: tone.map(|tone| murmur_f64(tone, "end")).unwrap_or(0.0),
    }
}

fn murmur_noise(value: &Value) -> Option<MurmurNoise> {
    let noise = value.get("noise")?;
    Some(MurmurNoise {
        filter: murmur_text(noise, "filter"),
        freq: murmur_f64(noise, "freq"),
        q: noise.get("q").and_then(Value::as_f64).unwrap_or(0.0),
        set: murmur_f64(noise, "set"),
        attack: murmur_f64(noise, "attack"),
        peak: murmur_f64(noise, "peak"),
        release: murmur_f64(noise, "release"),
        end: murmur_f64(noise, "end"),
    })
}

/// `schedule()` â€” one cycle's sounds, as events the audio module wires up.
pub fn murmur_schedule(
    cond: &str,
    man: &str,
    site: &str,
    start: f64,
    hr: f64,
    speed: f64,
    mvol: f64,
    sample_rate: f64,
) -> Vec<MurmurEvent> {
    let value = match murmur_call(murmur_core::port::schedule(
        Value::from(cond),
        Value::from(man),
        Value::from(site),
        Value::from(start),
        Value::from(hr),
        Value::from(speed),
        Value::from(mvol),
        Value::from(sample_rate),
    )) {
        Some(value) => value,
        None => return Vec::new(),
    };
    let mut events = Vec::new();
    for event in murmur_list(&value, "events") {
        match murmur_text(event, "kind").as_str() {
            "thump" => {
                let noise = match murmur_noise(event) {
                    Some(noise) => noise,
                    None => continue,
                };
                events.push(MurmurEvent::Thump {
                    time: murmur_f64(event, "time"),
                    dur: murmur_f64(event, "dur"),
                    partials: murmur_list(event, "partials")
                        .iter()
                        .map(|partial| MurmurPartial {
                            freq: murmur_f64(partial, "freq"),
                            start: murmur_f64(partial, "start"),
                            gain: murmur_f64(partial, "gain"),
                        })
                        .collect(),
                    tone: murmur_tone(event, "tone"),
                    noise,
                    stop: murmur_f64(event, "stop"),
                });
            }
            "click" => {
                let noise = match murmur_noise(event) {
                    Some(noise) => noise,
                    None => continue,
                };
                events.push(MurmurEvent::Click {
                    time: murmur_f64(event, "time"),
                    tone: murmur_tone(event, "tone"),
                    noise,
                    stop: murmur_f64(event, "stop"),
                });
            }
            "murmur" => {
                let envelope = murmur_list(event, "envelope")
                    .iter()
                    .map(|point| (murmur_f64(point, "time"), murmur_f64(point, "value")))
                    .collect();
                let am = event.get("am").map(|am| MurmurAm {
                    rate: murmur_f64(am, "rate"),
                    depth: murmur_f64(am, "depth"),
                    gain: murmur_f64(am, "gain"),
                    start: murmur_f64(am, "start"),
                    stop: murmur_f64(am, "stop"),
                });
                events.push(MurmurEvent::Murmur {
                    start: murmur_f64(event, "start"),
                    stop: murmur_f64(event, "stop"),
                    f: murmur_f64(event, "f"),
                    q: murmur_f64(event, "q"),
                    envelope,
                    am,
                });
            }
            _ => {}
        }
    }
    events
}

