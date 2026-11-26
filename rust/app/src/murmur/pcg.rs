//! The phonocardiogram: one heartbeat of paper, murmur envelopes, the trace and
//! the playhead that runs across it.
//!
//! The paper, phase band and labels are drawn once per change into an offscreen
//! canvas (`base`); every animation frame only stamps that canvas and draws the
//! playhead on top. The envelopes and the shape of the trace are the model's own
//! numbers — `envelope_series()` per column, `config()` for the events.

use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, CanvasTextAlign, CanvasTextBaseline, Document, HtmlCanvasElement, Window};

use crate::dom;
use crate::model_api::{self, MurmurConfig};

/// `sysDur(T)`: systole as a fraction of the cycle.
pub fn sys_dur(cycle: f64) -> f64 {
    0.1 + 0.25 * cycle
}

/// One cycle of the clock, in the same units as `state()` uses.
#[derive(Clone, Debug)]
pub struct Cycle {
    pub start: f64,
    pub t: f64,
    pub sys: f64,
}

/// What the playhead needs to place itself: the drawn cycle's time span.
struct Map {
    t0: f64,
    t1: f64,
    cycle: f64,
    width: f64,
}

impl Map {
    fn x(&self, t: f64) -> f64 {
        (t - self.t0) / (self.t1 - self.t0) * self.width
    }
}

/// One impulse drawn on the trace — S1, A2, P2, a click, a snap, S3, S4.
struct Event {
    t: f64,
    g: f64,
    f: f64,
    tau: f64,
    label: &'static str,
}

pub struct Trace {
    canvas: Option<HtmlCanvasElement>,
    context: Option<CanvasRenderingContext2d>,
    base: Option<HtmlCanvasElement>,
    base_context: Option<CanvasRenderingContext2d>,
    map: Option<Map>,
    accent: String,
    dpr: f64,
}

impl Trace {
    pub fn new(document: &Document) -> Trace {
        let canvas = dom::qs(document, "#pcg").and_then(|el| el.dyn_into::<HtmlCanvasElement>().ok());
        let context = canvas
            .as_ref()
            .and_then(|canvas| canvas.get_context("2d").ok().flatten())
            .and_then(|ctx| ctx.dyn_into::<CanvasRenderingContext2d>().ok());
        let base = document
            .create_element("canvas")
            .ok()
            .and_then(|el| el.dyn_into::<HtmlCanvasElement>().ok());
        let base_context = base
            .as_ref()
            .and_then(|canvas| canvas.get_context("2d").ok().flatten())
            .and_then(|ctx| ctx.dyn_into::<CanvasRenderingContext2d>().ok());
        Trace {
            canvas,
            context,
            base,
            base_context,
            map: None,
            accent: String::new(),
            dpr: 1.0,
        }
    }

    /// `drawPCG()` — resizes the canvas to its CSS box and paints the static layer.
    pub fn draw(
        &mut self,
        window: &Window,
        cond: &str,
        man: &str,
        site: &str,
        hr: f64,
        speed: f64,
        config: Option<&MurmurConfig>,
    ) {
        if !(hr > 0.0) {
            return;
        }
        let (canvas, base, context) = match (&self.canvas, &self.base, &self.base_context) {
            (Some(canvas), Some(base), Some(context)) => (canvas, base, context),
            _ => return,
        };

        let dpr = dom::dpr(window);
        let box_ = canvas.get_bounding_client_rect();
        let width = (box_.width() * dpr).round().max(300.0);
        let height = (160.0 * dpr).round();
        canvas.set_width(width.max(1.0) as u32);
        canvas.set_height(height.max(1.0) as u32);
        base.set_width(width.max(1.0) as u32);
        base.set_height(height.max(1.0) as u32);

        let cycle = 60.0 / hr;
        let sys = sys_dur(cycle);
        let dia = cycle - sys;
        let t0 = -0.06;
        let t1 = cycle - 0.06;
        let px = width / (t1 - t0);
        let pad_top = 22.0 * dpr;
        let pad_bottom = 24.0 * dpr;
        let mid = (pad_top + height - pad_bottom) / 2.0;
        let amp = (height - pad_bottom - pad_top) / 2.0 * 0.95;

        let paper = dom::css_var(window, "--paper");
        let grid1 = dom::css_var(window, "--grid1");
        let grid2 = dom::css_var(window, "--grid2");
        let accent = dom::css_var(window, "--accent");
        let muted = dom::css_var(window, "--muted");
        let ink = dom::css_var(window, "--ink");
        let jet = dom::css_var(window, "--jet");
        let trace_colour = dom::css_var(window, "--trace");

        // paper
        context.set_fill_style_str(&paper);
        context.fill_rect(0.0, 0.0, width, height);

        // the 0.04 s column rules and the five horizontal levels
        context.set_line_width(1.0);
        let mut t = (t0 / 0.04).ceil() * 0.04;
        while t < t1 {
            let x = (map_x(t, t0, t1, width)).round() + 0.5;
            let major = ((t / 0.04).round() as i64) % 5 == 0;
            context.set_stroke_style_str(if major { &grid2 } else { &grid1 });
            context.begin_path();
            context.move_to(x, 0.0);
            context.line_to(x, height - pad_bottom);
            context.stroke();
            t += 0.04;
        }
        for k in -5..=5i64 {
            let y = (mid + k as f64 * amp / 5.0).round() + 0.5;
            context.set_stroke_style_str(if k % 5 == 0 { &grid2 } else { &grid1 });
            context.begin_path();
            context.move_to(0.0, y);
            context.line_to(width, y);
            context.stroke();
        }

        // phase band
        let font_size = 11.0 * dpr;
        let _ = context.set_font(&format!(
            "{}px 'Atkinson Hyperlegible',system-ui,sans-serif",
            font_size
        ));
        let _ = context.set_text_baseline(CanvasTextBaseline::Middle);
        let sys_x = map_x(sys, t0, t1, width);
        context.set_fill_style_str(&accent);
        context.set_global_alpha(0.85);
        context.fill_rect(0.0, height - pad_bottom + 6.0 * dpr, sys_x, 4.0 * dpr);
        context.set_global_alpha(0.35);
        context.set_fill_style_str(&muted);
        context.fill_rect(sys_x, height - pad_bottom + 6.0 * dpr, width - sys_x, 4.0 * dpr);
        context.set_global_alpha(1.0);
        context.set_fill_style_str(&ink);
        let _ = context.set_text_align(CanvasTextAlign::Left);
        let _ = context.fill_text("systole", 2.0 * dpr, height - 7.0 * dpr);
        let _ = context.fill_text("diastole", sys_x + 6.0 * dpr, height - 7.0 * dpr);

        // the model's own envelopes, one column each
        let sweep = model_api::murmur_sweep(cond, man, site, t0, t1, 1.0 / px, hr, speed);
        let (gains, samples) = match &sweep {
            Some(sweep) => (sweep.gains.clone(), sweep.samples.clone()),
            None => (Vec::new(), Vec::new()),
        };
        let envelope = |x: usize, index: usize| -> f64 {
            samples
                .get(x)
                .and_then(|column| column.get(index))
                .copied()
                .unwrap_or(0.0)
        };

        context.set_fill_style_str(&jet);
        for (index, gain) in gains.iter().enumerate() {
            let k = (gain * 1.1).min(1.0) * 0.6;
            if k < 0.02 {
                continue;
            }
            context.set_global_alpha(0.22);
            context.begin_path();
            let mut x = 0.0;
            while x <= width {
                let column = x as usize;
                context.line_to(x, mid - envelope(column, index) * k * amp);
                x += 2.0;
            }
            let mut x = width;
            while x >= 0.0 {
                let column = x as usize;
                context.line_to(x, mid + envelope(column, index) * k * amp);
                x -= 2.0;
            }
            context.close_path();
            context.fill();
        }
        context.set_global_alpha(1.0);

        // the impulses: S1, A2/P2, clicks and snaps, S3 and S4
        let (s1g, a2g, p2g, split, extras) = match config {
            Some(config) => (
                config.s1g,
                config.a2g,
                config.p2g,
                config.split,
                config.extras.as_slice(),
            ),
            None => (0.0, 0.0, 0.0, 0.0, &[][..]),
        };
        let mut events = vec![Event {
            t: 0.0,
            g: s1g * 0.9,
            f: 42.0,
            tau: 0.022,
            label: "S1",
        }];
        let split_visible = p2g > 0.05 && split >= 25.0;
        events.push(Event {
            t: sys,
            g: a2g * 0.8,
            f: 55.0,
            tau: 0.016,
            label: if split_visible { "A2" } else { "S2" },
        });
        if p2g > 0.05 {
            events.push(Event {
                t: sys + split / 1000.0,
                g: p2g * 0.8,
                f: 58.0,
                tau: 0.015,
                label: if split_visible { "P2" } else { "" },
            });
        }
        for extra in extras {
            let low = extra.kind == "S3" || extra.kind == "S4";
            let label = match extra.kind.as_str() {
                "click" => "click",
                "snap" => "OS",
                "S3" => "S3",
                "S4" => "S4",
                _ => "",
            };
            events.push(Event {
                t: phase_time(extra.p, sys, dia),
                g: extra.g * if low { 0.55 } else { 0.85 },
                f: if low { 28.0 } else { 120.0 },
                tau: if low { 0.028 } else { 0.006 },
                label,
            });
        }

        // the trace itself: damped impulses plus the murmurs' filtered noise
        let mut seed: i64 = 7;
        let mut next_random = || {
            seed = (seed * 16807) % 2147483647;
            seed as f64 / 2147483647.0 * 2.0 - 1.0
        };
        let mut smoothed = vec![0.0f64; gains.len()];
        context.set_stroke_style_str(&trace_colour);
        context.set_line_width(1.3 * dpr);
        context.begin_path();
        let mut x = 0.0;
        while x < width {
            let time = t0 + x / px;
            let mut y = 0.0;
            for event in events.iter() {
                let dt = time - event.t;
                if dt >= 0.0 && dt < event.tau * 6.0 {
                    y += event.g
                        * (-dt / event.tau).exp()
                        * (std::f64::consts::TAU * event.f * dt).sin();
                }
            }
            let column = x as usize;
            for (index, gain) in gains.iter().enumerate() {
                let a = envelope(column, index) * (gain * 1.1).min(1.0);
                let mut noise = next_random();
                let low = config
                    .and_then(|config| config.murmurs.get(index))
                    .map(|murmur| murmur.f < 150.0)
                    .unwrap_or(false);
                if low {
                    if let Some(smooth) = smoothed.get_mut(index) {
                        *smooth = *smooth * 0.8 + noise * 0.2;
                        noise = *smooth * 2.6;
                    }
                }
                y += a * noise * 0.6;
            }
            let y = y.max(-1.0).min(1.0);
            if x == 0.0 {
                context.move_to(x, mid - y * amp);
            } else {
                context.line_to(x, mid - y * amp);
            }
            x += 1.0;
        }
        context.stroke();

        // labels above the trace, nudged apart so they never overlap
        context.set_fill_style_str(&ink);
        let _ = context.set_text_align(CanvasTextAlign::Center);
        let _ = context.set_font(&format!(
            "700 {}px 'Atkinson Hyperlegible',system-ui,sans-serif",
            font_size
        ));
        let mut labelled: Vec<&Event> = events.iter().filter(|event| !event.label.is_empty()).collect();
        labelled.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
        let mut last_x = -99.0;
        for event in labelled {
            let mut x = map_x(event.t, t0, t1, width) + 4.0 * dpr;
            if x - last_x < 22.0 * dpr {
                x = last_x + 22.0 * dpr;
            }
            last_x = x;
            let _ = context.fill_text(event.label, x, 11.0 * dpr);
        }

        self.accent = dom::css_var(window, "--accent");
        self.dpr = dpr;
        self.map = Some(Map {
            t0,
            t1,
            cycle,
            width,
        });
    }

    /// `drawPlayhead(ph)`: stamp the static layer, then a rule at the phase the
    /// heart is in right now.
    pub fn playhead(&self, cycle: &Cycle, p: f64) {
        let (canvas, context) = match (&self.canvas, &self.context) {
            (Some(canvas), Some(context)) => (canvas, context),
            _ => return,
        };
        let map = match &self.map {
            Some(map) => map,
            None => return,
        };
        let base = match &self.base {
            Some(base) => base,
            None => return,
        };
        if cycle.t <= 0.0 {
            return;
        }
        let _ = context.draw_image_with_html_canvas_element(base, 0.0, 0.0);
        let elapsed = if p < 1.0 {
            p * cycle.sys
        } else {
            cycle.sys + (p - 1.0) * (cycle.t - cycle.sys)
        };
        let mut t = elapsed * (map.cycle / cycle.t);
        if t > map.t1 {
            t -= map.cycle;
        }
        let x = map.x(t);
        let dpr = canvas.height() as f64 / 160.0;
        context.set_stroke_style_str(&self.accent);
        context.set_line_width(2.0 * dpr);
        context.begin_path();
        context.move_to(x, 0.0);
        context.line_to(x, canvas.height() as f64 - 24.0 * dpr);
        context.stroke();
    }
}

fn map_x(t: f64, t0: f64, t1: f64, width: f64) -> f64 {
    (t - t0) / (t1 - t0) * width
}

/// `tOf(p)`: a phase, as seconds into the drawn cycle.
fn phase_time(p: f64, sys: f64, dia: f64) -> f64 {
    if p < 1.0 {
        p * sys
    } else {
        sys + (p - 1.0) * dia
    }
}
