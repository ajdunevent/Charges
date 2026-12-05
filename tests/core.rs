use charges::core::canon;
use charges::core::generator::{Difficulty, Seed, generate, solved_grid};
use charges::core::grid::{Line, N, Piece, Puzzle, Transform};
use charges::core::rng::Rng;
use charges::core::rules::check;
use charges::core::solver::{count_solutions, solve, valid_lines};

#[test]
fn fourteen_valid_lines() {
    assert_eq!(valid_lines().len(), 14);
}

#[test]
fn solved_grid_count() {
    assert_eq!(count_solutions(&Puzzle::default(), usize::MAX), 11_222);
}

#[test]
fn solved_grids_are_valid() {
    let mut rng = Rng::new(7);
    for _ in 0..200 {
        let g = solved_grid(&mut rng);
        let p = Puzzle::default();
        assert!(check(&p, &g).is_empty());
        for line in Line::all() {
            let pos = line
                .cells()
                .iter()
                .filter(|&&i| g[i] == Some(Piece::Positron))
                .count();
            assert_eq!(pos, N / 2);
        }
    }
}

#[test]
fn generated_puzzles_are_unique_minimal_and_tiered() {
    for d in Difficulty::ALL {
        for v in 0..40u64 {
            let g = generate(Seed::new(d, v));
            assert_eq!(count_solutions(&g.puzzle, 2), 1, "{d:?} {v}");
            let (board, tier) = solve(&g.puzzle, d.tier()).unwrap();
            assert_eq!(tier, d.tier());
            assert_eq!(board, g.solution);
            for i in 0..g.puzzle.givens.len() {
                if g.puzzle.givens[i].is_some() {
                    let mut p = g.puzzle.clone();
                    p.givens[i] = None;
                    assert!(solve(&p, d.tier()).is_none(), "given {i} redundant");
                }
            }
            for e in 0..g.puzzle.markers.len() {
                if g.puzzle.markers[e].is_some() {
                    let mut p = g.puzzle.clone();
                    p.markers[e] = None;
                    assert!(solve(&p, d.tier()).is_none(), "marker {e} redundant");
                }
            }
        }
    }
}

#[test]
fn seeds_are_deterministic() {
    let s = Seed::new(Difficulty::Hard, 0x0123_4567_89ab_cdef);
    assert_eq!(generate(s).puzzle, generate(s).puzzle);
    assert_eq!(s.to_string(), "1-H-0123456789abcdef");
    assert_eq!("1-h-0123456789ABCDEF".parse::<Seed>(), Ok(s));
}

#[test]
fn key_is_symmetric() {
    for v in 0..20u64 {
        let p = generate(Seed::new(Difficulty::Medium, v)).puzzle;
        let k = canon::key(&p);
        assert_eq!(k.len(), 39);
        for t in Transform::all() {
            assert_eq!(canon::key(&t.apply(&p)), k);
        }
    }
}

#[test]
fn hints_count_once_per_cell() {
    let mut g = charges::core::game::Game::new(Seed::new(Difficulty::Easy, 3));
    g.note_hint(4);
    g.note_hint(4);
    g.note_hint(9);
    assert_eq!(g.hints, 2);
}
