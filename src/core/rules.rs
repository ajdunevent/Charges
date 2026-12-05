use super::grid::{Board, CELLS, EDGES, Line, N, Piece, Puzzle, edge_cells};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Violations {
    pub runs: Vec<Vec<usize>>,
    pub lines: Vec<Line>,
    pub edges: Vec<usize>,
}

impl Violations {
    pub fn is_empty(&self) -> bool {
        self.runs.is_empty() && self.lines.is_empty() && self.edges.is_empty()
    }

    pub fn cell_in_run(&self, i: usize) -> bool {
        self.runs.iter().any(|r| r.contains(&i))
    }

    pub fn cell_in_line(&self, i: usize) -> bool {
        self.lines.iter().any(|l| l.cells().contains(&i))
    }

    /// Cells to outline together, one group per break; breaks inside an outlined line are dropped.
    pub fn groups(&self) -> Vec<Vec<usize>> {
        let lines: Vec<Vec<usize>> = self.lines.iter().map(|l| l.cells().to_vec()).collect();
        let inside = |g: &[usize]| lines.iter().any(|l| g.iter().all(|c| l.contains(c)));
        let mut out = lines.clone();
        for g in self.runs.iter().cloned().chain(self.edges.iter().map(|&e| {
            let (a, b) = edge_cells(e);
            vec![a, b]
        })) {
            if !inside(&g) {
                out.push(g);
            }
        }
        out
    }

    pub fn clear_cell(&mut self, i: usize) {
        self.runs.retain(|r| !r.contains(&i));
        self.lines.retain(|l| !l.cells().contains(&i));
        self.edges.retain(|&e| {
            let (a, b) = edge_cells(e);
            a != i && b != i
        });
    }
}

pub fn check(puzzle: &Puzzle, board: &Board) -> Violations {
    let mut v = Violations::default();
    for line in Line::all() {
        let cells = line.cells();
        if [Piece::Positron, Piece::Electron]
            .iter()
            .any(|&p| cells.iter().filter(|&&i| board[i] == Some(p)).count() > N / 2)
        {
            v.lines.push(line);
        }
        let mut k = 0;
        while k < N {
            let Some(p) = board[cells[k]] else {
                k += 1;
                continue;
            };
            let mut end = k + 1;
            while end < N && board[cells[end]] == Some(p) {
                end += 1;
            }
            if end - k > 2 {
                v.runs.push(cells[k..end].to_vec());
            }
            k = end;
        }
    }
    for e in 0..EDGES {
        let Some(m) = puzzle.markers[e] else { continue };
        let (a, b) = edge_cells(e);
        if let (Some(x), Some(y)) = (board[a], board[b])
            && !m.holds(x, y)
        {
            v.edges.push(e);
        }
    }
    v
}

pub fn is_complete(board: &Board) -> bool {
    (0..CELLS).all(|i| board[i].is_some())
}
