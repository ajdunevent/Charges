use super::grid::{Board, CELLS, EDGES, Line, N, Piece, Puzzle, edge_cells};
use super::rng::Rng;
use super::solver::{solve, valid_lines};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Bumped whenever a change alters which puzzle a seed produces.
pub const VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Difficulty {
    #[default]
    Easy,
    Medium,
    Hard,
}

impl Difficulty {
    pub const ALL: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard];

    pub fn tier(self) -> u8 {
        match self {
            Difficulty::Easy => 1,
            Difficulty::Medium => 2,
            Difficulty::Hard => 3,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Difficulty::Easy => "Easy",
            Difficulty::Medium => "Medium",
            Difficulty::Hard => "Hard",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Difficulty::Easy => "easy",
            Difficulty::Medium => "medium",
            Difficulty::Hard => "hard",
        }
    }

    pub fn from_id(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|d| d.id() == s)
    }

    fn letter(self) -> char {
        match self {
            Difficulty::Easy => 'E',
            Difficulty::Medium => 'M',
            Difficulty::Hard => 'H',
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Seed {
    pub version: u32,
    pub difficulty: Difficulty,
    pub value: u64,
}

impl Seed {
    pub fn new(difficulty: Difficulty, value: u64) -> Self {
        Self {
            version: VERSION,
            difficulty,
            value,
        }
    }
}

impl fmt::Display for Seed {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{}-{}-{:016x}",
            self.version,
            self.difficulty.letter(),
            self.value
        )
    }
}

impl FromStr for Seed {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, ()> {
        let mut parts = s.trim().split('-');
        let version: u32 = parts.next().ok_or(())?.parse().map_err(|_| ())?;
        let letter = parts.next().ok_or(())?.to_ascii_uppercase();
        let difficulty = Difficulty::ALL
            .into_iter()
            .find(|d| letter == d.letter().to_string())
            .ok_or(())?;
        let hex = parts.next().ok_or(())?;
        if parts.next().is_some() || hex.is_empty() || hex.len() > 16 {
            return Err(());
        }
        let value = u64::from_str_radix(hex, 16).map_err(|_| ())?;
        if version != VERSION {
            return Err(());
        }
        Ok(Self {
            version,
            difficulty,
            value,
        })
    }
}

impl Serialize for Seed {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Seed {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        s.parse()
            .map_err(|_| serde::de::Error::custom("invalid seed"))
    }
}

pub fn solved_grid(rng: &mut Rng) -> Board {
    fn rec(rng: &mut Rng, rows: &mut Vec<[Piece; N]>) -> bool {
        if rows.len() == N {
            return true;
        }
        let mut order: Vec<&[Piece; N]> = valid_lines().iter().collect();
        rng.shuffle(&mut order);
        for cand in order {
            rows.push(*cand);
            if columns_ok(rows) && rec(rng, rows) {
                return true;
            }
            rows.pop();
        }
        false
    }
    fn columns_ok(rows: &[[Piece; N]]) -> bool {
        let n = rows.len();
        (0..N).all(|c| {
            let pos = rows.iter().filter(|r| r[c] == Piece::Positron).count();
            pos <= N / 2
                && n - pos <= N / 2
                && !(n >= 3 && rows[n - 1][c] == rows[n - 2][c] && rows[n - 1][c] == rows[n - 3][c])
        })
    }
    let mut rows = Vec::with_capacity(N);
    assert!(rec(rng, &mut rows));
    std::array::from_fn(|i| Some(rows[i / N][i % N]))
}

#[derive(Clone, Copy)]
enum Clue {
    Given(usize),
    Marker(usize),
}

fn set_clue(puzzle: &mut Puzzle, solution: &Board, clue: Clue, on: bool) {
    match clue {
        Clue::Given(i) => puzzle.givens[i] = on.then(|| solution[i].unwrap()),
        Clue::Marker(e) => {
            puzzle.markers[e] = on.then(|| {
                let (a, b) = edge_cells(e);
                if solution[a] == solution[b] {
                    super::grid::Marker::Same
                } else {
                    super::grid::Marker::Different
                }
            })
        }
    }
}

pub struct Generated {
    pub puzzle: Puzzle,
    pub solution: Board,
}

pub fn generate(seed: Seed) -> Generated {
    let tier = seed.difficulty.tier();
    let mut rng = Rng::new(seed.value ^ (u64::from(tier) << 56));
    loop {
        let solution = solved_grid(&mut rng);
        let mut clues: Vec<Clue> = (0..CELLS)
            .map(Clue::Given)
            .chain((0..EDGES).map(Clue::Marker))
            .collect();
        rng.shuffle(&mut clues);
        let mut puzzle = Puzzle::default();
        let mut used = Vec::new();
        for clue in clues {
            set_clue(&mut puzzle, &solution, clue, true);
            used.push(clue);
            if solve(&puzzle, tier).is_some() {
                break;
            }
        }
        rng.shuffle(&mut used);
        for clue in used {
            set_clue(&mut puzzle, &solution, clue, false);
            if solve(&puzzle, tier).is_none() {
                set_clue(&mut puzzle, &solution, clue, true);
            }
        }
        if solve(&puzzle, tier).is_some_and(|(_, t)| t == tier) && no_full_lines(&puzzle) {
            return Generated { puzzle, solution };
        }
    }
}

fn no_full_lines(puzzle: &Puzzle) -> bool {
    Line::all().all(|l| l.cells().iter().any(|&i| puzzle.givens[i].is_none()))
}
