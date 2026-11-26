//! The scrolling monitor: the paper (`#monGrid`) and the sweep (`#monTrace`).
//!
//! The trace is drawn, not cleared and redrawn: each frame appends the new
//! millimetres at the sweep cursor and erases the strip just ahead of it, which
//! is what gives the page its scrolling-recorder look.

use wasm_bindgen::JsCast;
use web_sys::{HtmlCanvasElement, HtmlElement};

use crate::dom;
use crate::draw;
use crate::ecg::state::App;
use crate::model_api;

impl App {
    /// The page's `sizeMon`: paper for the wrap's width, a 200 px tall monitor,
    /// and a sweep window wide enough for five seconds at 25 mm/s.
    pub fn size_mon(&mut self) {
        let wrap = match dom::qs(&self.document, "#monWrap") {
            Some(wrap) => wrap,
            None => return,
        };
        let width = wrap.client_width().max(0) as f64;
        let height = 200.0;
        self.mon.w = width;
        self.mon.h = height;
        self.mon.pxmm = (width / (5.0 * 25.0)).max(3.2).min(5.0);
        self.mon.win = width / (self.mon.pxmm * 25.0);
        self.mon.mid = height * 0.56;

        let grid_cv = dom::qs(&self.document, "#monGrid").and_then(|element| element.dyn_into::<HtmlCanvasElement>().ok());
        if let Some(grid_cv) = grid_cv {
            if let Some(grid_ctx) = draw::setup_canvas(&grid_cv, width, height, self.dpr) {
                let paper = dom::css_var(&self.window, "--paper");
                let grid1 = dom::css_var(&self.window, "--grid1");
                let grid2 = dom::css_var(&self.window, "--grid2");
                draw::grid(&grid_ctx, width, height, self.mon.pxmm, &paper, &grid1, &grid2);
            }
            if let Ok(html) = grid_cv.dyn_into::<HtmlElement>() {
                let _ = html.style().set_property("width", "100%");
                let _ = html.style().set_property("height", "100%");
            }
        }

        if let Some(trace_cv) = dom::qs(&self.document, "#monTrace").and_then(|element| element.dyn_into::<HtmlCanvasElement>().ok()) {
            if let Some(trace_ctx) = draw::setup_canvas(&trace_cv, width, height, self.dpr) {
                self.trace_cv = trace_cv;
                self.trace_ctx = trace_ctx;
            }
        }
        let _ = self.trace_cv.style().set_property("width", "100%");
        let _ = self.trace_cv.style().set_property("height", "100%");

        self.mon.px = None;
        self.mon.last_t = (self.sim_t - self.mon.win * 0.98).max(0.0);
        self.draw_mon();
    }

    /// The page's `drawMon`: append every whole 1/250 s step since the last
    /// frame, wrap the x back to the left of the window when the sweep passes
    /// the end, and erase the paper ahead of the cursor.
    pub fn draw_mon(&mut self) {
        let canvas = self.trace_cv.clone();
        let context = self.trace_ctx.clone();
        let dpr = if self.mon.w > 0.0 {
            canvas.width() as f64 / self.mon.w
        } else {
            self.dpr
        };
        let _ = context.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);

        let step = 1.0 / 250.0;
        let mut t = self.mon.last_t;
        if self.sim_t - t > self.mon.win {
            t = self.sim_t - self.mon.win * 0.98;
        }
        let mut times: Vec<f64> = Vec::new();
        let mut cursor = t;
        while cursor + step <= self.sim_t {
            cursor += step;
            times.push(cursor);
        }
        let values = model_api::sample(self.cond.id, self.lead, &times);

        let trace = dom::css_var(&self.window, "--trace");
        context.set_stroke_style_str(&trace);
        context.set_line_width(1.7);
        context.set_line_join("round");
        context.set_line_cap("round");
        context.begin_path();
        if let Some(px) = self.mon.px {
            context.move_to(px, self.mon.py);
        }
        let mut px = self.mon.px;
        let mut py = self.mon.py;
        for (time, value) in times.iter().zip(values.iter()) {
            let x = ((time % self.mon.win) / self.mon.win) * self.mon.w;
            let y = self.mon.mid - value * self.mon.pxmm * 10.0;
            match px {
                Some(previous) if x >= previous => context.line_to(x, y),
                _ => {
                    context.stroke();
                    context.begin_path();
                    context.move_to(x, y);
                }
            }
            px = Some(x);
            py = y;
        }
        context.stroke();

        if let Some(px) = px {
            context.clear_rect(px + 2.0, 0.0, 16.0, self.mon.h);
            if px + 18.0 > self.mon.w {
                context.clear_rect(0.0, 0.0, px + 18.0 - self.mon.w, self.mon.h);
            }
        }
        self.mon.px = px;
        self.mon.py = py;
        self.mon.last_t = cursor;
    }
}
