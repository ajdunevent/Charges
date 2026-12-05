use crate::paint;
use charges::core::grid::{
    Board, CELLS, EDGES, Marker, N, Piece, edge_cells, is_horizontal, row_col,
};
use charges::core::rules::Violations;
use gtk::prelude::*;
use gtk::{gdk, glib};
use std::cell::{Cell, RefCell};
use std::f64::consts::{FRAC_PI_2, PI};
use std::rc::Rc;

#[derive(Clone, Default)]
pub struct HintMark {
    pub target: usize,
    pub wrong: bool,
    pub cells: Vec<usize>,
    pub edges: Vec<usize>,
}

#[derive(Default)]
struct State {
    board: Vec<Option<Piece>>,
    givens: Vec<bool>,
    markers: Vec<Option<Marker>>,
    violations: Violations,
    hint: Option<HintMark>,
    pulse: f64,
}

type Handler = Rc<RefCell<Option<Box<dyn Fn(usize, Action)>>>>;

#[derive(Clone, Copy)]
pub enum Action {
    Primary,
    Secondary,
    Clear,
}

pub struct BoardView {
    pub widget: gtk::AspectFrame,
    tiles: Vec<gtk::DrawingArea>,
    markers: gtk::DrawingArea,
    state: Rc<RefCell<State>>,
    handler: Handler,
}

fn is_dark() -> bool {
    adw::StyleManager::default().is_dark()
}

impl BoardView {
    pub fn new() -> Rc<Self> {
        let state: Rc<RefCell<State>> = Rc::new(RefCell::new(State {
            board: vec![None; CELLS],
            givens: vec![false; CELLS],
            markers: vec![None; EDGES],
            pulse: 1.0,
            ..Default::default()
        }));
        let handler: Handler = Rc::default();
        let grid = gtk::Grid::builder()
            .row_homogeneous(true)
            .column_homogeneous(true)
            .build();
        let mut tiles = Vec::with_capacity(CELLS);
        for i in 0..CELLS {
            let tile = gtk::DrawingArea::builder()
                .accessible_role(gtk::AccessibleRole::Button)
                .focusable(true)
                .hexpand(true)
                .vexpand(true)
                .build();
            let st = state.clone();
            tile.set_draw_func(move |w, cr, width, height| {
                draw_dot(w, cr, width, height, i, &st.borrow())
            });
            attach_input(&tile, i, &handler);
            let (r, c) = row_col(i);
            grid.attach(&tile, c as i32, r as i32, 1, 1);
            tiles.push(tile);
        }
        let markers = gtk::DrawingArea::builder().can_target(false).build();
        let st = state.clone();
        markers.set_draw_func(move |w, cr, width, height| {
            draw_markers(w, cr, width, height, &st.borrow())
        });
        let overlay = gtk::Overlay::builder().child(&grid).build();
        overlay.add_overlay(&markers);
        let frame = gtk::AspectFrame::builder()
            .ratio(1.0)
            .obey_child(false)
            .child(&overlay)
            .build();
        frame.add_css_class("board");
        frame.set_accessible_role(gtk::AccessibleRole::Grid);
        frame.update_property(&[gtk::accessible::Property::Label("Board")]);
        let widget = frame;
        let view = Rc::new(Self {
            widget,
            tiles,
            markers,
            state,
            handler,
        });
        let weak = Rc::downgrade(&view);
        adw::StyleManager::default().connect_dark_notify(move |_| {
            if let Some(v) = weak.upgrade() {
                v.redraw();
            }
        });
        view
    }

    pub fn connect_action(&self, f: impl Fn(usize, Action) + 'static) {
        *self.handler.borrow_mut() = Some(Box::new(f));
    }

    pub fn set_puzzle(&self, givens: &[Option<Piece>], markers: &[Option<Marker>]) {
        let mut s = self.state.borrow_mut();
        s.givens = givens.iter().map(Option::is_some).collect();
        s.markers = markers.to_vec();
        s.violations = Violations::default();
        s.hint = None;
        s.pulse = 1.0;
    }

    pub fn set_board(&self, board: &Board) {
        self.state.borrow_mut().board = board.to_vec();
        self.update_labels();
        self.redraw();
    }

    pub fn set_violations(&self, v: Violations) {
        self.state.borrow_mut().violations = v;
        self.redraw();
    }

    pub fn clear_cell_marks(&self, i: usize) {
        let mut s = self.state.borrow_mut();
        s.violations.clear_cell(i);
        s.hint = None;
    }

    pub fn set_hint(&self, hint: Option<HintMark>) {
        let target = hint.as_ref().map(|h| h.target);
        self.state.borrow_mut().hint = hint;
        self.redraw();
        if let Some(t) = target {
            self.tiles[t].grab_focus();
        }
    }

    pub fn focus_cell(&self, i: usize) {
        self.tiles[i].grab_focus();
    }

    pub fn pulse(&self, done: impl FnOnce() + 'static) {
        let start = Rc::new(Cell::new(None::<i64>));
        let state = self.state.clone();
        let tiles = self.tiles.clone();
        let done = RefCell::new(Some(done));
        self.markers.add_tick_callback(move |_, clock| {
            let now = clock.frame_time();
            let t0 = start.get().unwrap_or_else(|| {
                start.set(Some(now));
                now
            });
            let t = (now - t0) as f64 / 600_000.0;
            let stop = t >= 1.0;
            state.borrow_mut().pulse = if stop {
                1.0
            } else {
                1.0 + 0.18 * (t * std::f64::consts::PI).sin()
            };
            for d in &tiles {
                d.queue_draw();
            }
            if stop {
                if let Some(f) = done.borrow_mut().take() {
                    f();
                }
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
    }

    pub fn redraw(&self) {
        for d in &self.tiles {
            d.queue_draw();
        }
        self.markers.queue_draw();
    }

    fn update_labels(&self) {
        let s = self.state.borrow();
        for (i, tile) in self.tiles.iter().enumerate() {
            let (r, c) = row_col(i);
            let what = s.board[i].map_or("empty", Piece::name);
            let given = if s.givens[i] { ", given" } else { "" };
            let label = format!("Row {}, column {}, {what}{given}", r + 1, c + 1);
            tile.update_property(&[gtk::accessible::Property::Label(&label)]);
        }
    }
}

fn attach_input(tile: &gtk::DrawingArea, i: usize, handler: &Handler) {
    let long_pressed = Rc::new(Cell::new(false));
    let fire = {
        let handler = handler.clone();
        move |a: Action| {
            if let Some(f) = handler.borrow().as_ref() {
                f(i, a);
            }
        }
    };
    let click = gtk::GestureClick::builder().button(0).build();
    let lp = long_pressed.clone();
    let f = fire.clone();
    click.connect_released(move |g, _, _, _| {
        g.set_state(gtk::EventSequenceState::Claimed);
        if lp.replace(false) {
            return;
        }
        if g.current_button() == gdk::BUTTON_SECONDARY {
            f(Action::Secondary);
        } else {
            f(Action::Primary);
        }
    });
    tile.add_controller(click);
    let long = gtk::GestureLongPress::new();
    let lp = long_pressed.clone();
    let f = fire.clone();
    long.connect_pressed(move |_, _, _| {
        lp.set(true);
        f(Action::Secondary);
    });
    long.connect_cancelled({
        let lp = long_pressed.clone();
        move |_| lp.set(false)
    });
    tile.add_controller(long);
    let keys = gtk::EventControllerKey::new();
    keys.connect_key_pressed(move |_, key, _, _| match key {
        gdk::Key::space | gdk::Key::Return | gdk::Key::KP_Enter => {
            fire(Action::Primary);
            glib::Propagation::Stop
        }
        gdk::Key::BackSpace | gdk::Key::Delete => {
            fire(Action::Clear);
            glib::Propagation::Stop
        }
        _ => glib::Propagation::Proceed,
    });
    tile.add_controller(keys);
    let focus = gtk::EventControllerFocus::new();
    focus.connect_enter(|c| {
        if let Some(w) = c.widget() {
            w.queue_draw();
        }
    });
    focus.connect_leave(|c| {
        if let Some(w) = c.widget() {
            w.queue_draw();
        }
    });
    tile.add_controller(focus);
}

fn draw_dot(
    w: &gtk::DrawingArea,
    cr: &gtk::cairo::Context,
    width: i32,
    height: i32,
    i: usize,
    s: &State,
) {
    let dark = is_dark();
    let fg = w.color();
    let err = paint::error_color(dark);
    let (wf, hf) = (f64::from(width), f64::from(height));
    let size = wf.min(hf);
    let (cx, cy) = (wf / 2.0, hf / 2.0);
    let inset = size * 0.04;
    let round = |cr: &gtk::cairo::Context| {
        let (x, y, ww, hh, r) = (
            inset,
            inset,
            wf - 2.0 * inset,
            hf - 2.0 * inset,
            size * 0.18,
        );
        cr.new_path();
        cr.arc(x + ww - r, y + r, r, -std::f64::consts::FRAC_PI_2, 0.0);
        cr.arc(x + ww - r, y + hh - r, r, 0.0, std::f64::consts::FRAC_PI_2);
        cr.arc(
            x + r,
            y + hh - r,
            r,
            std::f64::consts::FRAC_PI_2,
            std::f64::consts::PI,
        );
        cr.arc(
            x + r,
            y + r,
            r,
            std::f64::consts::PI,
            1.5 * std::f64::consts::PI,
        );
        cr.close_path();
    };
    round(cr);
    let tint = match (s.givens[i], is_dark()) {
        (true, false) => 0.22,
        (true, true) => 0.2,
        (false, false) => 0.035,
        (false, true) => 0.05,
    };
    paint::set(cr, &fg, tint);
    let _ = cr.fill();
    if s.hint.as_ref().is_some_and(|h| h.cells.contains(&i)) {
        round(cr);
        paint::set(cr, &fg, 0.08);
        let _ = cr.fill();
    }
    if let Some(p) = s.board[i] {
        let r = size * 0.33 * if s.givens[i] { 1.0 } else { s.pulse };
        paint::draw_piece(cr, (cx, cy), r, p);
    }
    if let Some(h) = s.hint.as_ref().filter(|h| h.target == i) {
        let c = if h.wrong { err } else { fg };
        round(cr);
        cr.set_line_width(size * 0.04);
        cr.set_dash(&[size * 0.08, size * 0.06], 0.0);
        paint::set(cr, &c, 0.9);
        let _ = cr.stroke();
        cr.set_dash(&[], 0.0);
    }
    if w.has_visible_focus() {
        round(cr);
        cr.set_line_width(2.0);
        paint::set(cr, &fg, 0.6);
        let _ = cr.stroke();
    }
}

fn draw_markers(
    w: &gtk::DrawingArea,
    cr: &gtk::cairo::Context,
    width: i32,
    _height: i32,
    s: &State,
) {
    let dark = is_dark();
    let fg = w.color();
    let err = paint::error_color(dark);
    let cell = f64::from(width) / N as f64;
    let size = cell * 0.17;
    let bg = paint::window_bg(dark);
    let inset = cell * 0.015;
    let radius = cell * 0.2;
    cr.set_line_width(cell * 0.055);
    paint::set(cr, &err, 1.0);
    for g in s.violations.groups() {
        let (r0, c0) = g.iter().map(|&i| row_col(i)).min().unwrap();
        let (r1, c1) = g.iter().map(|&i| row_col(i)).max().unwrap();
        let (x, y) = (c0 as f64 * cell + inset, r0 as f64 * cell + inset);
        let (w, h) = (
            (c1 - c0 + 1) as f64 * cell - 2.0 * inset,
            (r1 - r0 + 1) as f64 * cell - 2.0 * inset,
        );
        cr.new_path();
        cr.arc(x + w - radius, y + radius, radius, -FRAC_PI_2, 0.0);
        cr.arc(x + w - radius, y + h - radius, radius, 0.0, FRAC_PI_2);
        cr.arc(x + radius, y + h - radius, radius, FRAC_PI_2, PI);
        cr.arc(x + radius, y + radius, radius, PI, 1.5 * PI);
        cr.close_path();
        let _ = cr.stroke();
    }
    for e in 0..EDGES {
        let Some(m) = s.markers[e] else { continue };
        let (a, _) = edge_cells(e);
        let (r, c) = row_col(a);
        let (mut x, mut y) = ((c as f64 + 0.5) * cell, (r as f64 + 0.5) * cell);
        if is_horizontal(e) {
            x += cell / 2.0;
        } else {
            y += cell / 2.0;
        }
        let (color, alpha) = if s.hint.as_ref().is_some_and(|h| h.edges.contains(&e)) {
            (fg, 1.0)
        } else {
            (fg, 0.6)
        };
        paint::draw_marker(cr, (x, y), size, m, (&color, alpha), Some(&bg));
    }
}
