//! Canvas helpers shared by both labs.
//!
//! These mirror the page's own `setupCanvas` and `grid` exactly: the same
//! device-pixel-ratio maths, the same millimetre paper, the same rounding to
//! half pixels so the 1 px rules stay crisp.

use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

/// Sizes a canvas for the device pixel ratio and returns a context whose
/// transform is in CSS pixels — the page's `setupCanvas`.
pub fn setup_canvas(canvas: &HtmlCanvasElement, width: f64, height: f64, dpr: f64) -> Option<CanvasRenderingContext2d> {
    canvas.set_width((width * dpr).round() as u32);
    canvas.set_height((height * dpr).round() as u32);
    let style = canvas.style();
    let _ = style.set_property("width", &format!("{width}px"));
    let _ = style.set_property("height", &format!("{height}px"));
    let context = canvas.get_context("2d").ok().flatten()?.dyn_into::<CanvasRenderingContext2d>().ok()?;
    let _ = context.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
    Some(context)
}

/// The ECG paper: 1 mm minor squares, 5 mm major lines, on the paper colour.
/// `paper`, `grid1` and `grid2` are the CSS custom properties the page reads.
pub fn grid(context: &CanvasRenderingContext2d, width: f64, height: f64, pxmm: f64, paper: &str, grid1: &str, grid2: &str) {
    context.set_fill_style_str(paper);
    context.fill_rect(0.0, 0.0, width, height);

    context.set_line_width(1.0);
    context.set_stroke_style_str(grid1);
    let mut index = 0.0;
    while index * pxmm <= width {
        if index as i64 % 5 != 0 {
            let x = (index * pxmm).round() + 0.5;
            context.begin_path();
            context.move_to(x, 0.0);
            context.line_to(x, height);
            context.stroke();
        }
        index += 1.0;
    }
    index = 0.0;
    while index * pxmm <= height {
        if index as i64 % 5 != 0 {
            let y = (index * pxmm).round() + 0.5;
            context.begin_path();
            context.move_to(0.0, y);
            context.line_to(width, y);
            context.stroke();
        }
        index += 1.0;
    }

    context.set_stroke_style_str(grid2);
    context.set_line_width(1.2);
    let mut x = 0.0;
    while x <= width {
        let px = x.round() + 0.5;
        context.begin_path();
        context.move_to(px, 0.0);
        context.line_to(px, height);
        context.stroke();
        x += pxmm * 5.0;
    }
    let mut y = 0.0;
    while y <= height {
        let py = y.round() + 0.5;
        context.begin_path();
        context.move_to(0.0, py);
        context.line_to(width, py);
        context.stroke();
        y += pxmm * 5.0;
    }
}

/// A polyline through `(x, y)` pairs, in one path and one stroke.
pub fn polyline(context: &CanvasRenderingContext2d, points: &[(f64, f64)]) {
    if points.len() < 2 {
        return;
    }
    context.begin_path();
    context.move_to(points[0].0, points[0].1);
    for (x, y) in &points[1..] {
        context.line_to(*x, *y);
    }
    context.stroke();
}

/// `ctx.clearRect` over the whole backing store, in device pixels.
pub fn clear(canvas: &HtmlCanvasElement, context: &CanvasRenderingContext2d) {
    let width = canvas.width() as f64;
    let height = canvas.height() as f64;
    let _ = context.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    context.clear_rect(0.0, 0.0, width, height);
}
