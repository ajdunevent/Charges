use super::grid::{Board, EDGES, Line, Marker, N, Piece, Puzzle, edge_cells};
use super::rules::is_complete;
use std::sync::OnceLock;

/// The 14 ways to fill a line: three of each piece and no run of three.
pub fn valid_lines() -> &'static [[Piece; N]] {
    static LINES: OnceLock<Vec<[Piece; N]>> = OnceLock::new();
    LINES.get_or_init(|| {
        (0u32..1 << N)
            .filter(|m| m.count_ones() as usize == N / 2)
            .map(|m| {
                std::array::from_fn(|k| {
                    if m >> k & 1 == 1 {
                        Piece::Positron
                    } else {
                        Piece::Electron
                    }
                })
            })
            .filter(|l: &[Piece; N]| (0..N - 2).all(|k| !(l[k] == l[k + 1] && l[k] == l[k + 2])))
            .collect()
    })
}

/// What the opposite piece would break, found by playing it out within the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Broken {
    Run(Piece),
    Count(Piece),
    Marker(Marker),
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    Pair {
        pair: [usize; 2],
    },
    Gap {
        ends: [usize; 2],
    },
    Marker {
        edge: usize,
        from: usize,
        marker: Marker,
    },
    Count {
        line: Line,
    },
    DifferentPairs {
        line: Line,
        edges: Vec<usize>,
    },
    SamePair {
        line: Line,
        edge: usize,
    },
    Enumeration {
        line: Line,
        broken: Broken,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub cell: usize,
    pub piece: Piece,
    pub tier: u8,
    pub reason: Reason,
}

impl Step {
    pub fn explain(&self, board: &Board) -> String {
        let p = self.piece;
        match &self.reason {
            Reason::Pair { pair } => {
                let q = board[pair[0]].unwrap_or(p.opposite());
                format!(
                    "Two {} sit side by side, so the space next to them is {}.",
                    q.token_plural(),
                    p.token_article()
                )
            }
            Reason::Gap { ends } => {
                let q = board[ends[0]].unwrap_or(p.opposite());
                format!(
                    "A space between two {} is {}.",
                    q.token_plural(),
                    p.token_article()
                )
            }
            Reason::Marker { from, marker, .. } => {
                let q = board[*from].map_or("[?]", |q| q.token());
                match marker {
                    Marker::Same => format!("The = marker makes this space match the {q}."),
                    Marker::Different => {
                        format!("The × marker makes this space the opposite of the {q}.")
                    }
                }
            }
            Reason::Count { line } => format!(
                "This {} already holds three {}, so the rest are {}.",
                line.noun(),
                p.opposite().token_plural(),
                p.token_plural()
            ),
            Reason::DifferentPairs { line, .. } => format!(
                "Each × pair in this {} holds one of each, which uses up its {}, so this space is {}.",
                line.noun(),
                p.opposite().token_plural(),
                p.token_article()
            ),
            Reason::SamePair { line, .. } => format!(
                "The = pair in this {} needs two of the same piece, and only {} have room for two.",
                line.noun(),
                p.token_plural()
            ),
            Reason::Enumeration { line, broken } => {
                let q = p.opposite();
                let noun = line.noun();
                let why = match broken {
                    Broken::Run(x) => format!(
                        "would mean three {} in a row in this {noun}",
                        x.token_plural()
                    ),
                    Broken::Count(x) => {
                        format!("would put four {} in this {noun}", x.token_plural())
                    }
                    Broken::Marker(Marker::Same) => {
                        format!("would break an = marker in this {noun}")
                    }
                    Broken::Marker(Marker::Different) => {
                        format!("would break a × marker in this {noun}")
                    }
                    Broken::Unknown => format!("would leave no valid way to finish this {noun}"),
                };
                format!(
                    "{} here {why}, so it must be {}.",
                    q.token_capital(),
                    p.token_article()
                )
            }
        }
    }

    pub fn related_cells(&self) -> Vec<usize> {
        match &self.reason {
            Reason::Pair { pair } => pair.to_vec(),
            Reason::Gap { ends } => ends.to_vec(),
            Reason::Marker { from, .. } => vec![*from],
            Reason::Count { line } | Reason::Enumeration { line, .. } => line.cells().to_vec(),
            Reason::DifferentPairs { line, .. } | Reason::SamePair { line, .. } => {
                line.cells().to_vec()
            }
        }
    }

    pub fn related_edges(&self) -> Vec<usize> {
        match &self.reason {
            Reason::Marker { edge, .. } | Reason::SamePair { edge, .. } => vec![*edge],
            Reason::DifferentPairs { edges, .. } => edges.clone(),
            _ => Vec::new(),
        }
    }
}

fn tier1(puzzle: &Puzzle, board: &Board) -> Option<Step> {
    for line in Line::all() {
        let c = line.cells();
        for k in 0..N - 2 {
            let (a, b, d) = (board[c[k]], board[c[k + 1]], board[c[k + 2]]);
            let step = |cell: usize, p: Piece, reason| Step {
                cell,
                piece: p.opposite(),
                tier: 1,
                reason,
            };
            match (a, b, d) {
                (Some(x), Some(y), None) if x == y => {
                    return Some(step(
                        c[k + 2],
                        x,
                        Reason::Pair {
                            pair: [c[k], c[k + 1]],
                        },
                    ));
                }
                (None, Some(x), Some(y)) if x == y => {
                    return Some(step(
                        c[k],
                        x,
                        Reason::Pair {
                            pair: [c[k + 1], c[k + 2]],
                        },
                    ));
                }
                (Some(x), None, Some(y)) if x == y => {
                    return Some(step(
                        c[k + 1],
                        x,
                        Reason::Gap {
                            ends: [c[k], c[k + 2]],
                        },
                    ));
                }
                _ => {}
            }
        }
    }
    for e in 0..EDGES {
        let Some(m) = puzzle.markers[e] else { continue };
        let (a, b) = edge_cells(e);
        let (from, to) = match (board[a], board[b]) {
            (Some(_), None) => (a, b),
            (None, Some(_)) => (b, a),
            _ => continue,
        };
        return Some(Step {
            cell: to,
            piece: m.partner(board[from].unwrap()),
            tier: 1,
            reason: Reason::Marker {
                edge: e,
                from,
                marker: m,
            },
        });
    }
    for line in Line::all() {
        let c = line.cells();
        for p in [Piece::Positron, Piece::Electron] {
            if c.iter().filter(|&&i| board[i] == Some(p)).count() == N / 2
                && let Some(&cell) = c.iter().find(|&&i| board[i].is_none())
            {
                return Some(Step {
                    cell,
                    piece: p.opposite(),
                    tier: 1,
                    reason: Reason::Count { line },
                });
            }
        }
    }
    None
}

fn tier2(puzzle: &Puzzle, board: &Board) -> Option<Step> {
    for line in Line::all() {
        let c = line.cells();
        let edges = line.edges();
        let mut paired = [false; N];
        let mut diff_edges = Vec::new();
        for k in 0..N - 1 {
            if puzzle.markers[edges[k]] == Some(Marker::Different)
                && board[c[k]].is_none()
                && board[c[k + 1]].is_none()
                && !paired[k]
            {
                paired[k] = true;
                paired[k + 1] = true;
                diff_edges.push(edges[k]);
            }
        }
        for p in [Piece::Positron, Piece::Electron] {
            let have = c.iter().filter(|&&i| board[i] == Some(p)).count();
            if !diff_edges.is_empty()
                && have + diff_edges.len() == N / 2
                && let Some(k) = (0..N).find(|&k| board[c[k]].is_none() && !paired[k])
            {
                return Some(Step {
                    cell: c[k],
                    piece: p.opposite(),
                    tier: 2,
                    reason: Reason::DifferentPairs {
                        line,
                        edges: diff_edges.clone(),
                    },
                });
            }
        }
        for k in 0..N - 1 {
            if puzzle.markers[edges[k]] != Some(Marker::Same)
                || board[c[k]].is_some()
                || board[c[k + 1]].is_some()
            {
                continue;
            }
            for p in [Piece::Positron, Piece::Electron] {
                let have = c.iter().filter(|&&i| board[i] == Some(p)).count();
                if have + 2 > N / 2 {
                    return Some(Step {
                        cell: c[k],
                        piece: p.opposite(),
                        tier: 2,
                        reason: Reason::SamePair {
                            line,
                            edge: edges[k],
                        },
                    });
                }
            }
        }
    }
    None
}

pub fn line_candidates(puzzle: &Puzzle, board: &Board, line: Line) -> Vec<[Piece; N]> {
    let c = line.cells();
    let edges = line.edges();
    valid_lines()
        .iter()
        .filter(|cand| {
            (0..N).all(|k| board[c[k]].is_none_or(|p| p == cand[k]))
                && (0..N - 1)
                    .all(|k| puzzle.markers[edges[k]].is_none_or(|m| m.holds(cand[k], cand[k + 1])))
        })
        .copied()
        .collect()
}

fn tier3(puzzle: &Puzzle, board: &Board, strict: bool) -> Option<Step> {
    let mut fallback = None;
    for line in Line::all() {
        let c = line.cells();
        if c.iter().all(|&i| board[i].is_some()) {
            continue;
        }
        let cands = line_candidates(puzzle, board, line);
        let Some(first) = cands.first() else { continue };
        for k in 0..N {
            if board[c[k]].is_none() && cands.iter().all(|cand| cand[k] == first[k]) {
                let broken = refute(puzzle, board, line, k, first[k].opposite());
                let step = Step {
                    cell: c[k],
                    piece: first[k],
                    tier: 3,
                    reason: Reason::Enumeration { line, broken },
                };
                if broken != Broken::Unknown {
                    return Some(step);
                }
                fallback.get_or_insert(step);
            }
        }
    }
    if strict { None } else { fallback }
}

/// Plays `q` at position `k` of the line and follows single-line rules until one breaks.
fn refute(puzzle: &Puzzle, board: &Board, line: Line, k: usize, q: Piece) -> Broken {
    let c = line.cells();
    let edges = line.edges();
    let mut v: [Option<Piece>; N] = std::array::from_fn(|j| board[c[j]]);
    v[k] = Some(q);
    loop {
        for x in [Piece::Positron, Piece::Electron] {
            if v.iter().filter(|&&y| y == Some(x)).count() > N / 2 {
                return Broken::Count(x);
            }
        }
        for j in 0..N - 2 {
            if let Some(x) = v[j]
                && v[j + 1] == Some(x)
                && v[j + 2] == Some(x)
            {
                return Broken::Run(x);
            }
        }
        for j in 0..N - 1 {
            if let (Some(m), Some(x), Some(y)) = (puzzle.markers[edges[j]], v[j], v[j + 1])
                && !m.holds(x, y)
            {
                return Broken::Marker(m);
            }
        }
        let mut changed = false;
        for x in [Piece::Positron, Piece::Electron] {
            if v.iter().filter(|&&y| y == Some(x)).count() == N / 2 {
                for cell in v.iter_mut().filter(|y| y.is_none()) {
                    *cell = Some(x.opposite());
                    changed = true;
                }
            }
        }
        for j in 0..N - 2 {
            let fill = match (v[j], v[j + 1], v[j + 2]) {
                (Some(x), Some(y), None) if x == y => Some((j + 2, x)),
                (None, Some(x), Some(y)) if x == y => Some((j, x)),
                (Some(x), None, Some(y)) if x == y => Some((j + 1, x)),
                _ => None,
            };
            if let Some((at, x)) = fill {
                v[at] = Some(x.opposite());
                changed = true;
            }
        }
        for j in 0..N - 1 {
            if let Some(m) = puzzle.markers[edges[j]] {
                match (v[j], v[j + 1]) {
                    (Some(x), None) => {
                        v[j + 1] = Some(m.partner(x));
                        changed = true;
                    }
                    (None, Some(x)) => {
                        v[j] = Some(m.partner(x));
                        changed = true;
                    }
                    _ => {}
                }
            }
        }
        if !changed {
            return Broken::Unknown;
        }
    }
}

/// The easiest step from here; a line check whose reason can't be spelled out is a last resort.
pub fn next_step(puzzle: &Puzzle, board: &Board, max_tier: u8) -> Option<Step> {
    step_with(puzzle, board, max_tier, false)
}

fn step_with(puzzle: &Puzzle, board: &Board, max_tier: u8, strict: bool) -> Option<Step> {
    tier1(puzzle, board)
        .or_else(|| (max_tier >= 2).then(|| tier2(puzzle, board)).flatten())
        .or_else(|| {
            (max_tier >= 3)
                .then(|| tier3(puzzle, board, strict))
                .flatten()
        })
}

/// Solves by deduction only; returns the board and the highest tier used, or `None` if stuck.
pub fn solve(puzzle: &Puzzle, max_tier: u8) -> Option<(Board, u8)> {
    let mut board = puzzle.board();
    let mut used = 1;
    while !is_complete(&board) {
        let step = step_with(puzzle, &board, max_tier, true)?;
        used = used.max(step.tier);
        board[step.cell] = Some(step.piece);
    }
    Some((board, used))
}

/// Counts solutions by brute force, stopping at `limit`.
pub fn count_solutions(puzzle: &Puzzle, limit: usize) -> usize {
    fn rec(puzzle: &Puzzle, board: &mut Board, row: usize, limit: usize, found: &mut usize) {
        if *found >= limit {
            return;
        }
        if row == N {
            let ok = Line::all()
                .filter(|l| matches!(l, Line::Column(_)))
                .all(|l| !line_candidates(puzzle, board, l).is_empty());
            if ok {
                *found += 1;
            }
            return;
        }
        for cand in line_candidates(puzzle, board, Line::Row(row)) {
            let saved: Vec<_> = (0..N).map(|k| board[row * N + k]).collect();
            for k in 0..N {
                board[row * N + k] = Some(cand[k]);
            }
            let cols_ok = (0..N).all(|col| {
                let ok_marker = row == 0 || {
                    let e = super::grid::edge_between((row - 1) * N + col, row * N + col).unwrap();
                    puzzle.markers[e]
                        .is_none_or(|m| m.holds(board[(row - 1) * N + col].unwrap(), cand[col]))
                };
                ok_marker && column_prefix_ok(board, col, row)
            });
            if cols_ok {
                rec(puzzle, board, row + 1, limit, found);
            }
            for k in 0..N {
                board[row * N + k] = saved[k];
            }
        }
    }
    fn column_prefix_ok(board: &Board, col: usize, row: usize) -> bool {
        let cells: Vec<Piece> = (0..=row).map(|r| board[r * N + col].unwrap()).collect();
        let pos = cells.iter().filter(|&&p| p == Piece::Positron).count();
        if pos > N / 2 || cells.len() - pos > N / 2 {
            return false;
        }
        !(row >= 2 && cells[row] == cells[row - 1] && cells[row] == cells[row - 2])
    }
    let mut board = puzzle.board();
    let mut found = 0;
    rec(puzzle, &mut board, 0, limit, &mut found);
    found
}
