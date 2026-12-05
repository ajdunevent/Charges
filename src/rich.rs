use crate::paint;
use charges::core::grid::Piece;
use gtk::prelude::*;
use gtk::{gdk, glib};

enum Part<'a> {
    Text(&'a str),
    Piece(Piece, &'static str),
}

fn parts(text: &str) -> Vec<Part<'_>> {
    const TOKENS: [(&str, Piece, &str); 8] = [
        ("[A +]", Piece::Positron, "A positron"),
        ("[A -]", Piece::Electron, "An electron"),
        ("[a +]", Piece::Positron, "a positron"),
        ("[a -]", Piece::Electron, "an electron"),
        ("[+s]", Piece::Positron, "positrons"),
        ("[-s]", Piece::Electron, "electrons"),
        ("[+]", Piece::Positron, "positron"),
        ("[-]", Piece::Electron, "electron"),
    ];
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('[') {
        let hit = TOKENS.iter().find(|(t, ..)| rest[start..].starts_with(t));
        match hit {
            Some((t, p, words)) => {
                out.push(Part::Text(&rest[..start]));
                out.push(Part::Piece(*p, words));
                rest = &rest[start + t.len()..];
            }
            None => {
                out.push(Part::Text(&rest[..=start]));
                rest = &rest[start + 1..];
            }
        }
    }
    out.push(Part::Text(rest));
    out
}

/// The text with every piece token written out, for screen readers.
pub fn plain(text: &str) -> String {
    parts(text)
        .into_iter()
        .map(|p| match p {
            Part::Text(t) => t,
            Part::Piece(_, w) => w,
        })
        .collect()
}

mod imp {
    use super::*;
    use gtk::graphene;
    use gtk::subclass::prelude::*;
    use std::cell::Cell;

    #[derive(Default)]
    pub struct PieceIcon {
        pub positron: Cell<bool>,
        pub size: Cell<i32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PieceIcon {
        const NAME: &'static str = "ChargesPieceIcon";
        type Type = super::PieceIcon;
        type Interfaces = (gdk::Paintable,);
    }

    impl ObjectImpl for PieceIcon {}

    impl PaintableImpl for PieceIcon {
        fn intrinsic_width(&self) -> i32 {
            self.size.get()
        }

        fn intrinsic_height(&self) -> i32 {
            self.size.get()
        }

        fn snapshot(&self, snapshot: &gdk::Snapshot, width: f64, height: f64) {
            let Some(snapshot) = snapshot.downcast_ref::<gtk::Snapshot>() else {
                return;
            };
            let rect = graphene::Rect::new(0.0, 0.0, width as f32, height as f32);
            let cr = snapshot.append_cairo(&rect);
            let p = if self.positron.get() {
                Piece::Positron
            } else {
                Piece::Electron
            };
            let r = width.min(height) * 0.44;
            paint::draw_piece(&cr, (width / 2.0, height / 2.0 - r * 0.02), r, p);
        }
    }
}

glib::wrapper! {
    pub struct PieceIcon(ObjectSubclass<imp::PieceIcon>) @implements gdk::Paintable;
}

fn icon(p: Piece, px: i32) -> PieceIcon {
    let icon: PieceIcon = glib::Object::new();
    let imp = gtk::subclass::prelude::ObjectSubclassIsExt::imp(&icon);
    imp.positron.set(p == Piece::Positron);
    imp.size.set(px);
    icon
}

pub fn view(justify: gtk::Justification) -> gtk::TextView {
    let v = gtk::TextView::builder()
        .editable(false)
        .cursor_visible(false)
        .focusable(false)
        .wrap_mode(gtk::WrapMode::WordChar)
        .justification(justify)
        .accessible_role(gtk::AccessibleRole::Label)
        .build();
    v.add_css_class("rich");
    v
}

pub fn set(view: &gtk::TextView, text: &str) {
    let buffer = view.buffer();
    buffer.set_text("");
    let px = 18;
    let lower = buffer.tag_table().lookup("lower").unwrap_or_else(|| {
        let t = gtk::TextTag::builder()
            .name("lower")
            .rise(-4 * gtk::pango::SCALE)
            .build();
        buffer.tag_table().add(&t);
        t
    });
    let mut end = buffer.end_iter();
    for part in parts(text) {
        match part {
            Part::Text(t) => buffer.insert(&mut end, t),
            Part::Piece(p, _) => {
                let offset = end.offset();
                buffer.insert_paintable(&mut end, &icon(p, px));
                let start = buffer.iter_at_offset(offset);
                buffer.apply_tag(&lower, &start, &end);
            }
        }
    }
    view.update_property(&[gtk::accessible::Property::Label(&plain(text))]);
}
