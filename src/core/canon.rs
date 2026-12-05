use super::grid::{CELLS, EDGES, Marker, Piece, Puzzle, Transform};

fn trits(p: &Puzzle) -> [u8; CELLS + EDGES] {
    std::array::from_fn(|k| {
        if k < CELLS {
            match p.givens[k] {
                None => 0,
                Some(Piece::Positron) => 1,
                Some(Piece::Electron) => 2,
            }
        } else {
            match p.markers[k - CELLS] {
                None => 0,
                Some(Marker::Same) => 1,
                Some(Marker::Different) => 2,
            }
        }
    })
}

/// The smallest encoding over all 16 symmetries, as 39 hex digits (96 base-3 digits fit in 153 bits).
pub fn key(p: &Puzzle) -> String {
    let best = Transform::all().map(|t| trits(&t.apply(p))).min().unwrap();
    let mut n = [0u64; 3];
    for t in best {
        let mut carry = u128::from(t);
        for limb in n.iter_mut().rev() {
            let v = u128::from(*limb) * 3 + carry;
            *limb = v as u64;
            carry = v >> 64;
        }
    }
    format!("{:07x}{:016x}{:016x}", n[0], n[1], n[2])
}
