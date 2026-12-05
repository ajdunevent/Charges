use charges::core::grid::{Marker, Piece};
use gtk::cairo::Context;
use gtk::gdk::RGBA;

fn hex(s: &str) -> RGBA {
    RGBA::parse(s).unwrap()
}

pub fn error_color(dark: bool) -> RGBA {
    if dark { hex("#f6d32d") } else { hex("#e5a50a") }
}

pub fn set(cr: &Context, c: &RGBA, alpha: f64) {
    cr.set_source_rgba(
        c.red().into(),
        c.green().into(),
        c.blue().into(),
        f64::from(c.alpha()) * alpha,
    );
}

fn shades(p: Piece) -> (RGBA, RGBA, RGBA) {
    match p {
        Piece::Positron => (hex("#f66151"), hex("#e01b24"), hex("#a51d2d")),
        Piece::Electron => (hex("#62a0ea"), hex("#1c71d8"), hex("#1a5fb4")),
    }
}

pub fn draw_piece(cr: &Context, (cx, cy): (f64, f64), r: f64, p: Piece) {
    let tau = std::f64::consts::TAU;
    let (light, face, lip) = shades(p);
    cr.new_path();
    cr.arc(cx, cy + r * 0.07, r, 0.0, tau);
    set(cr, &lip, 1.0);
    let _ = cr.fill();
    let top = cy - r * 0.03;
    let grad = gtk::cairo::LinearGradient::new(0.0, top - r, 0.0, top + r);
    grad.add_color_stop_rgb(
        0.0,
        light.red().into(),
        light.green().into(),
        light.blue().into(),
    );
    grad.add_color_stop_rgb(
        0.55,
        face.red().into(),
        face.green().into(),
        face.blue().into(),
    );
    grad.add_color_stop_rgb(
        1.0,
        face.red().into(),
        face.green().into(),
        face.blue().into(),
    );
    cr.new_path();
    cr.arc(cx, top, r * 0.95, 0.0, tau);
    let _ = cr.set_source(&grad);
    let _ = cr.fill();
    cr.save().ok();
    cr.translate(cx, top - r * 0.5);
    cr.scale(r * 0.62, r * 0.27);
    cr.arc(0.0, 0.0, 1.0, 0.0, tau);
    cr.restore().ok();
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.22);
    let _ = cr.fill();
    let half = r * 0.4;
    let sign = |dy: f64| {
        cr.move_to(cx - half, top + dy);
        cr.line_to(cx + half, top + dy);
        if p == Piece::Positron {
            cr.move_to(cx, top - half + dy);
            cr.line_to(cx, top + half + dy);
        }
    };
    cr.set_line_width(r * 0.24);
    cr.set_line_cap(gtk::cairo::LineCap::Round);
    sign(r * 0.06);
    set(cr, &lip, 0.45);
    let _ = cr.stroke();
    sign(0.0);
    cr.set_source_rgb(1.0, 1.0, 1.0);
    let _ = cr.stroke();
}

pub fn window_bg(dark: bool) -> RGBA {
    if dark { hex("#242424") } else { hex("#fafafa") }
}

fn marker_path(cr: &Context, x: f64, y: f64, size: f64, m: Marker) {
    let h = size / 2.0;
    match m {
        Marker::Same => {
            for dy in [-0.28, 0.28] {
                cr.move_to(x - h, y + dy * size);
                cr.line_to(x + h, y + dy * size);
            }
        }
        Marker::Different => {
            let d = h * 0.85;
            cr.move_to(x - d, y - d);
            cr.line_to(x + d, y + d);
            cr.move_to(x + d, y - d);
            cr.line_to(x - d, y + d);
        }
    }
}

/// Draws the marker over a halo of `halo` so it stays legible on top of outlines.
pub fn draw_marker(
    cr: &Context,
    (x, y): (f64, f64),
    size: f64,
    m: Marker,
    (color, alpha): (&RGBA, f64),
    halo: Option<&RGBA>,
) {
    cr.set_line_cap(gtk::cairo::LineCap::Round);
    if let Some(bg) = halo {
        cr.set_line_width(size * 0.62);
        marker_path(cr, x, y, size, m);
        set(cr, bg, 1.0);
        let _ = cr.stroke();
    }
    cr.set_line_width(size * 0.22);
    marker_path(cr, x, y, size, m);
    set(cr, color, alpha);
    let _ = cr.stroke();
}
