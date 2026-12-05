use serde::{Deserialize, Serialize};

pub const N: usize = 6;
pub const CELLS: usize = N * N;
pub const H_EDGES: usize = N * (N - 1);
pub const EDGES: usize = 2 * H_EDGES;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Piece {
    Positron,
    Electron,
}

impl Piece {
    pub fn opposite(self) -> Self {
        match self {
            Piece::Positron => Piece::Electron,
            Piece::Electron => Piece::Positron,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Piece::Positron => "positron",
            Piece::Electron => "electron",
        }
    }

    /// Placeholders that the interface draws as icons: `[+]`, `[+s]`, and `[a +]` (plural and with an article).
    pub fn token(self) -> &'static str {
        match self {
            Piece::Positron => "[+]",
            Piece::Electron => "[-]",
        }
    }

    pub fn token_plural(self) -> &'static str {
        match self {
            Piece::Positron => "[+s]",
            Piece::Electron => "[-s]",
        }
    }

    pub fn token_article(self) -> &'static str {
        match self {
            Piece::Positron => "[a +]",
            Piece::Electron => "[a -]",
        }
    }

    pub fn token_capital(self) -> &'static str {
        match self {
            Piece::Positron => "[A +]",
            Piece::Electron => "[A -]",
        }
    }

    pub fn with_article(self) -> &'static str {
        match self {
            Piece::Positron => "a positron",
            Piece::Electron => "an electron",
        }
    }

    pub fn plural(self) -> &'static str {
        match self {
            Piece::Positron => "positrons",
            Piece::Electron => "electrons",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Marker {
    Same,
    Different,
}

impl Marker {
    pub fn holds(self, a: Piece, b: Piece) -> bool {
        match self {
            Marker::Same => a == b,
            Marker::Different => a != b,
        }
    }

    pub fn partner(self, known: Piece) -> Piece {
        match self {
            Marker::Same => known,
            Marker::Different => known.opposite(),
        }
    }
}

pub type Board = [Option<Piece>; CELLS];

pub fn idx(r: usize, c: usize) -> usize {
    r * N + c
}

pub fn row_col(i: usize) -> (usize, usize) {
    (i / N, i % N)
}

/// Edges `0..H_EDGES` join `(r, c)` to `(r, c + 1)`; the rest join `(r, c)` to `(r + 1, c)`.
pub fn edge_cells(e: usize) -> (usize, usize) {
    if e < H_EDGES {
        let (r, c) = (e / (N - 1), e % (N - 1));
        (idx(r, c), idx(r, c + 1))
    } else {
        let e = e - H_EDGES;
        let (r, c) = (e / N, e % N);
        (idx(r, c), idx(r + 1, c))
    }
}

pub fn edge_between(a: usize, b: usize) -> Option<usize> {
    let (a, b) = (a.min(b), a.max(b));
    let ((ra, ca), (rb, cb)) = (row_col(a), row_col(b));
    if ra == rb && cb == ca + 1 {
        Some(ra * (N - 1) + ca)
    } else if ca == cb && rb == ra + 1 {
        Some(H_EDGES + ra * N + ca)
    } else {
        None
    }
}

pub fn is_horizontal(e: usize) -> bool {
    e < H_EDGES
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Line {
    Row(usize),
    Column(usize),
}

impl Line {
    pub fn all() -> impl Iterator<Item = Line> {
        (0..N).map(Line::Row).chain((0..N).map(Line::Column))
    }

    pub fn cells(self) -> [usize; N] {
        std::array::from_fn(|k| match self {
            Line::Row(r) => idx(r, k),
            Line::Column(c) => idx(k, c),
        })
    }

    /// The edge between positions `k` and `k + 1` of the line.
    pub fn edges(self) -> [usize; N - 1] {
        let cells = self.cells();
        std::array::from_fn(|k| edge_between(cells[k], cells[k + 1]).unwrap())
    }

    pub fn noun(self) -> &'static str {
        match self {
            Line::Row(_) => "row",
            Line::Column(_) => "column",
        }
    }

    pub fn of_cell(i: usize) -> [Line; 2] {
        let (r, c) = row_col(i);
        [Line::Row(r), Line::Column(c)]
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Puzzle {
    pub givens: Vec<Option<Piece>>,
    pub markers: Vec<Option<Marker>>,
}

impl Default for Puzzle {
    fn default() -> Self {
        Self {
            givens: vec![None; CELLS],
            markers: vec![None; EDGES],
        }
    }
}

impl Puzzle {
    pub fn board(&self) -> Board {
        std::array::from_fn(|i| self.givens[i])
    }

    pub fn clue_count(&self) -> usize {
        self.givens.iter().flatten().count() + self.markers.iter().flatten().count()
    }
}

/// One of the 16 symmetries: `rot` quarter turns, an optional mirror, and an optional piece swap.
#[derive(Clone, Copy, Debug)]
pub struct Transform {
    pub rot: u8,
    pub mirror: bool,
    pub swap: bool,
}

impl Transform {
    pub fn all() -> impl Iterator<Item = Transform> {
        (0..16).map(|k| Transform {
            rot: k & 3,
            mirror: k & 4 != 0,
            swap: k & 8 != 0,
        })
    }

    pub fn cell(self, i: usize) -> usize {
        let (mut r, mut c) = row_col(i);
        if self.mirror {
            c = N - 1 - c;
        }
        for _ in 0..self.rot {
            (r, c) = (c, N - 1 - r);
        }
        idx(r, c)
    }

    pub fn piece(self, p: Piece) -> Piece {
        if self.swap { p.opposite() } else { p }
    }

    pub fn apply(self, p: &Puzzle) -> Puzzle {
        let mut out = Puzzle::default();
        for i in 0..CELLS {
            out.givens[self.cell(i)] = p.givens[i].map(|x| self.piece(x));
        }
        for e in 0..EDGES {
            let (a, b) = edge_cells(e);
            let e2 = edge_between(self.cell(a), self.cell(b)).unwrap();
            out.markers[e2] = p.markers[e];
        }
        out
    }
}
