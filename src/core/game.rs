use super::canon;
use super::generator::{Seed, generate};
use super::grid::{Board, CELLS, Piece, Puzzle};
use super::rules::{self, Violations};
use super::solver::{Step, next_step};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    pub cell: usize,
    pub before: Option<Piece>,
    pub after: Option<Piece>,
}

pub enum Hint {
    Wrong(usize),
    Step(Step),
}

pub struct Game {
    pub seed: Seed,
    pub puzzle: Puzzle,
    pub solution: Board,
    pub board: Board,
    pub key: String,
    pub hints: u32,
    hinted: Vec<usize>,
    undo: Vec<Change>,
    redo: Vec<Change>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedGame {
    pub seed: Seed,
    pub board: Vec<Option<Piece>>,
    pub undo: Vec<Change>,
    pub redo: Vec<Change>,
    pub hints: u32,
    #[serde(default)]
    pub hinted: Vec<usize>,
    pub elapsed_ms: u64,
}

impl Game {
    pub fn new(seed: Seed) -> Self {
        let g = generate(seed);
        let key = canon::key(&g.puzzle);
        Self {
            seed,
            board: g.puzzle.board(),
            puzzle: g.puzzle,
            solution: g.solution,
            key,
            hints: 0,
            hinted: Vec::new(),
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    pub fn restore(saved: &SavedGame) -> Option<Self> {
        let mut g = Self::new(saved.seed);
        if saved.board.len() != CELLS
            || (0..CELLS)
                .any(|i| g.puzzle.givens[i].is_some() && saved.board[i] != g.puzzle.givens[i])
        {
            return None;
        }
        g.board = std::array::from_fn(|i| saved.board[i]);
        g.undo = saved.undo.clone();
        g.redo = saved.redo.clone();
        g.hinted = saved.hinted.clone();
        g.hints = saved.hints.max(g.hinted.len() as u32);
        Some(g)
    }

    pub fn save(&self, elapsed_ms: u64) -> SavedGame {
        SavedGame {
            seed: self.seed,
            board: self.board.to_vec(),
            undo: self.undo.clone(),
            redo: self.redo.clone(),
            hints: self.hints,
            hinted: self.hinted.clone(),
            elapsed_ms,
        }
    }

    pub fn is_given(&self, i: usize) -> bool {
        self.puzzle.givens[i].is_some()
    }

    fn apply(&mut self, cell: usize, after: Option<Piece>) -> bool {
        let before = self.board[cell];
        if self.is_given(cell) || before == after {
            return false;
        }
        self.board[cell] = after;
        self.undo.push(Change {
            cell,
            before,
            after,
        });
        self.redo.clear();
        true
    }

    /// Primary cycles blank, positron, electron; secondary sets an electron, or clears one.
    pub fn cycle(&mut self, cell: usize, secondary: bool) -> bool {
        let next = match (self.board[cell], secondary) {
            (None, false) => Some(Piece::Positron),
            (Some(Piece::Positron), false) => Some(Piece::Electron),
            (Some(Piece::Electron), _) => None,
            (_, true) => Some(Piece::Electron),
        };
        self.apply(cell, next)
    }

    pub fn clear(&mut self, cell: usize) -> bool {
        self.apply(cell, None)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self) -> Option<usize> {
        let c = self.undo.pop()?;
        self.board[c.cell] = c.before;
        self.redo.push(c);
        Some(c.cell)
    }

    pub fn redo(&mut self) -> Option<usize> {
        let c = self.redo.pop()?;
        self.board[c.cell] = c.after;
        self.undo.push(c);
        Some(c.cell)
    }

    pub fn restart(&mut self) -> bool {
        let any = self.can_undo();
        while self.undo().is_some() {}
        any
    }

    pub fn violations(&self) -> Violations {
        rules::check(&self.puzzle, &self.board)
    }

    pub fn is_solved(&self) -> bool {
        rules::is_complete(&self.board) && self.violations().is_empty()
    }

    /// Counts a hint once per cell it points at.
    pub fn note_hint(&mut self, cell: usize) {
        if !self.hinted.contains(&cell) {
            self.hinted.push(cell);
            self.hints += 1;
        }
    }

    pub fn hint(&self) -> Option<Hint> {
        if let Some(i) =
            (0..CELLS).find(|&i| self.board[i].is_some() && self.board[i] != self.solution[i])
        {
            return Some(Hint::Wrong(i));
        }
        next_step(&self.puzzle, &self.board, 3).map(Hint::Step)
    }
}
