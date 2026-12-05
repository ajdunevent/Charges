use crate::paint;
use adw::prelude::*;
use charges::core::generator::Seed;
use charges::core::grid::{Marker, Piece};

pub fn play_seed(parent: &impl IsA<gtk::Widget>, play: impl Fn(Seed) + 'static) {
    let entry = gtk::Entry::builder()
        .placeholder_text("1-E-0123456789abcdef")
        .activates_default(true)
        .build();
    entry.update_property(&[gtk::accessible::Property::Label("Seed")]);
    let dialog = adw::AlertDialog::builder()
        .heading("Play Seed")
        .body("Enter a puzzle seed.")
        .extra_child(&entry)
        .close_response("cancel")
        .default_response("play")
        .build();
    dialog.add_response("cancel", "_Cancel");
    dialog.add_response("play", "_Play");
    dialog.set_response_appearance("play", adw::ResponseAppearance::Suggested);
    dialog.set_response_enabled("play", false);
    let d = dialog.downgrade();
    entry.connect_changed(move |e| {
        if let Some(d) = d.upgrade() {
            d.set_response_enabled("play", e.text().parse::<Seed>().is_ok());
        }
    });
    let e = entry.clone();
    dialog.connect_response(Some("play"), move |_, _| {
        if let Ok(seed) = e.text().parse() {
            play(seed);
        }
    });
    dialog.present(Some(parent));
    entry.grab_focus();
}

pub fn puzzle_info(parent: &impl IsA<gtk::Widget>, seed: Seed) {
    let label = gtk::Label::builder()
        .label(seed.to_string())
        .selectable(true)
        .css_classes(["monospace", "title-4"])
        .build();
    let dialog = adw::AlertDialog::builder()
        .heading("Puzzle Info")
        .body(format!(
            "{} puzzle. Share this seed to let someone play the same puzzle.",
            seed.difficulty.name()
        ))
        .extra_child(&label)
        .close_response("close")
        .build();
    dialog.add_response("close", "_Close");
    dialog.add_response("copy", "C_opy Seed");
    let parent_widget = parent.clone().upcast::<gtk::Widget>();
    dialog.connect_response(Some("copy"), move |_, _| {
        parent_widget.clipboard().set_text(&seed.to_string());
    });
    dialog.present(Some(parent));
}

enum Example {
    Same,
    Different,
    Run,
}

fn example(kind: Example) -> gtk::DrawingArea {
    let area = gtk::DrawingArea::builder()
        .content_width(200)
        .content_height(50)
        .halign(gtk::Align::Center)
        .build();
    area.set_draw_func(move |w, cr, width, height| {
        let fg = w.color();
        let pieces: &[Piece] = match kind {
            Example::Same => &[Piece::Positron, Piece::Positron],
            Example::Different => &[Piece::Electron, Piece::Positron],
            Example::Run => &[Piece::Electron, Piece::Electron, Piece::Positron],
        };
        let cell = f64::from(height) * 1.1;
        let x0 = (f64::from(width) - cell * pieces.len() as f64) / 2.0;
        let cy = f64::from(height) / 2.0;
        for (k, p) in pieces.iter().enumerate() {
            let cx = x0 + (k as f64 + 0.5) * cell;
            paint::draw_piece(cr, (cx, cy), f64::from(height) * 0.34, *p);
        }
        let m = match kind {
            Example::Same => Some(Marker::Same),
            Example::Different => Some(Marker::Different),
            Example::Run => None,
        };
        if let Some(m) = m {
            paint::draw_marker(cr, (x0 + cell, cy), cell * 0.17, m, (&fg, 0.6), None);
        }
    });
    area.set_accessible_role(gtk::AccessibleRole::Img);
    area
}

pub fn how_to_play(parent: &impl IsA<gtk::Widget>) {
    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .margin_start(18)
        .margin_end(18)
        .margin_top(6)
        .margin_bottom(24)
        .build();
    let para = |text: &str| {
        let v = crate::rich::view(gtk::Justification::Left);
        crate::rich::set(&v, text);
        v
    };
    content.append(&para(
        "Fill every space with [a +] or [a -]. Tap a space to cycle through [+], [-], and empty.",
    ));
    let rules = [
        (
            "Every row and every column holds three [+s] and three [-s].",
            None,
        ),
        (
            "No more than two of the same piece may sit next to each other, across or down.",
            Some((
                Example::Run,
                "Two electrons side by side are followed by a positron.",
            )),
        ),
        (
            "Spaces joined by = hold the same piece.",
            Some((Example::Same, "Two positrons joined by =.")),
        ),
        (
            "Spaces joined by × hold different pieces.",
            Some((
                Example::Different,
                "An electron and a positron joined by ×.",
            )),
        ),
    ];
    for (text, ex) in rules {
        content.append(&para(text));
        if let Some((kind, alt)) = ex {
            let a = example(kind);
            a.update_property(&[gtk::accessible::Property::Label(alt)]);
            content.append(&a);
        }
    }
    content.append(&para(
        "Every puzzle has exactly one solution, and each step can be worked out from what is already on the board, so no guessing is needed.",
    ));
    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .child(&content)
        .build();
    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    view.set_content(Some(&scroller));
    let dialog = adw::Dialog::builder()
        .title("How to Play")
        .content_width(420)
        .child(&view)
        .build();
    dialog.present(Some(parent));
}

pub fn about(parent: &impl IsA<gtk::Widget>) {
    let about = adw::AboutDialog::builder()
        .application_name("Charges")
        .application_icon(crate::APP_ID)
        .developer_name("Charges Contributors")
        .version(env!("CARGO_PKG_VERSION"))
        .website("https://dev.dunevent.net/aj/Charges")
        .issue_url("https://dev.dunevent.net/aj/Charges/issues")
        .license_type(gtk::License::Gpl30)
        .copyright("© 2026 Charges Contributors")
        .build();
    about.add_link("Donate", "https://dunevent.net/donate");
    about.present(Some(parent));
}

pub fn shortcuts(parent: &impl IsA<gtk::Window>) {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<interface>
  <object class="GtkShortcutsWindow" id="shortcuts">
    <property name="modal">true</property>
    <child>
      <object class="GtkShortcutsSection">
        <child>
          <object class="GtkShortcutsGroup">
            <property name="title">Board</property>
            <child><object class="GtkShortcutsShortcut"><property name="title">Move between spaces</property><property name="accelerator">Left Right Up Down</property></object></child>
            <child><object class="GtkShortcutsShortcut"><property name="title">Cycle the space</property><property name="accelerator">space Return</property></object></child>
            <child><object class="GtkShortcutsShortcut"><property name="title">Clear the space</property><property name="accelerator">BackSpace Delete</property></object></child>
          </object>
        </child>
        <child>
          <object class="GtkShortcutsGroup">
            <property name="title">Game</property>
            <child><object class="GtkShortcutsShortcut"><property name="title">Undo</property><property name="accelerator">&lt;Control&gt;z</property></object></child>
            <child><object class="GtkShortcutsShortcut"><property name="title">Redo</property><property name="accelerator">&lt;Control&gt;&lt;Shift&gt;z</property></object></child>
            <child><object class="GtkShortcutsShortcut"><property name="title">Hint</property><property name="accelerator">&lt;Control&gt;h</property></object></child>
            <child><object class="GtkShortcutsShortcut"><property name="title">Restart</property><property name="accelerator">&lt;Control&gt;r</property></object></child>
            <child><object class="GtkShortcutsShortcut"><property name="title">New puzzle</property><property name="accelerator">&lt;Control&gt;n</property></object></child>
          </object>
        </child>
        <child>
          <object class="GtkShortcutsGroup">
            <property name="title">General</property>
            <child><object class="GtkShortcutsShortcut"><property name="title">How to play</property><property name="accelerator">F1</property></object></child>
            <child><object class="GtkShortcutsShortcut"><property name="title">Keyboard shortcuts</property><property name="accelerator">&lt;Control&gt;question</property></object></child>
            <child><object class="GtkShortcutsShortcut"><property name="title">Quit</property><property name="accelerator">&lt;Control&gt;q</property></object></child>
          </object>
        </child>
      </object>
    </child>
  </object>
</interface>"#;
    let builder = gtk::Builder::from_string(xml);
    let w: gtk::ShortcutsWindow = builder.object("shortcuts").unwrap();
    w.set_transient_for(Some(parent));
    w.present();
}
