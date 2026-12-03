advent_of_code::solution!(3);

/// A grid line (row, column or diagonal) as a bitset, padded with K zero words
/// so a K-word window starting anywhere inside the line never reads past it.
type Line<const K: usize> = [[u64; K]; 2];

fn set<const K: usize>(line: &mut Line<K>, b: usize) {
    line.as_flattened_mut()[b / 64] |= 1 << (b % 64);
}

/// The K words of `line` starting at bit `start`: bit `i` of the result is bit
/// `start + i` of the line.
#[inline]
fn window<const K: usize>(line: &Line<K>, start: usize) -> [u64; K] {
    let words = line.as_flattened();
    let (ws, bs) = (start / 64, start % 64);
    // `(hi << 1) << (63 - bs)` is `hi << (64 - bs)` without overflowing at bs == 0.
    std::array::from_fn(|i| words[i + ws] >> bs | (words[i + ws + 1] << 1) << (63 - bs))
}

/// Popcount of `m` restricted to bits `0..hi`.
#[inline]
fn count_below<const K: usize>(m: [u64; K], hi: usize) -> usize {
    let mut res = 0;
    for (i, mut w) in m.into_iter().enumerate() {
        let base = i * 64;
        if base >= hi {
            break;
        }
        if hi < base + 64 {
            w &= (1u64 << (hi - base)) - 1;
        }
        res += w.count_ones() as usize;
    }
    res
}

struct Grid {
    width: usize,
    height: usize,
    /// Tree coordinates in reading order.
    trees: Vec<(usize, usize)>,
}

impl From<&str> for Grid {
    /// Treats the input as a flat `(width + 1)`-stride buffer (lines end in
    /// `\n`) and scans it 64 bytes at a time for `#`, which is sparse.
    fn from(s: &str) -> Self {
        let bytes = s.trim_end_matches('\n').as_bytes();
        let width = bytes
            .iter()
            .position(|&b| b == b'\n')
            .unwrap_or(bytes.len());
        let stride = width + 1;
        let height = bytes.len().div_ceil(stride);
        assert_eq!(bytes.len(), height * stride - 1, "ragged input");

        let mut trees = Vec::new();
        for (c, chunk) in bytes.chunks(64).enumerate() {
            let (mut hash, mut bad) = (0u64, false);
            for (i, &b) in chunk.iter().enumerate() {
                hash |= ((b == b'#') as u64) << i;
                bad |= !matches!(b, b'#' | b'.' | b'\n');
            }
            assert!(!bad, "invalid character in input");
            while hash != 0 {
                let pos = c * 64 + hash.trailing_zeros() as usize;
                trees.push((pos % stride, pos / stride));
                hash &= hash - 1;
            }
        }
        Self {
            width,
            height,
            trees,
        }
    }
}

/// Runs `$f::<K>` with K the number of 64-bit words needed for the longest line.
macro_rules! dispatch {
    ($self:ident, $f:ident) => {
        match $self.width.max($self.height).div_ceil(64) {
            0 | 1 => $self.$f::<1>(),
            2 => $self.$f::<2>(),
            3 => $self.$f::<3>(),
            4 => $self.$f::<4>(),
            n => unimplemented!("grids longer than 256 ({n} words)"),
        }
    };
}

impl Grid {
    fn rows<const K: usize>(&self) -> Vec<Line<K>> {
        let mut rows = vec![[[0; K]; 2]; self.height];
        for &(x, y) in &self.trees {
            set(&mut rows[y], x);
        }
        rows
    }

    /// Axis-aligned squares: for every pair of rows `d` apart, the columns with a
    /// tree in both rows are `common`; a square of side `d` is a pair of such
    /// columns also `d` apart, i.e. a set bit in `common & (common >> d)`.
    fn regular_square_count(&self) -> usize {
        dispatch!(self, regular_square_count_k)
    }

    fn regular_square_count_k<const K: usize>(&self) -> usize {
        let rows = self.rows::<K>();
        let mut res = 0;
        for (y, top) in rows.iter().enumerate() {
            for (d, btm) in rows[y + 1..].iter().enumerate().map(|(i, r)| (i + 1, r)) {
                let mut common: Line<K> = [[0; K]; 2];
                for i in 0..K {
                    common[0][i] = top[0][i] & btm[0][i];
                }
                let shifted = window(&common, d);
                let m = std::array::from_fn(|i| common[0][i] & shifted[i]);
                res += count_below::<K>(m, K * 64);
            }
        }
        res
    }

    /// Any square has exactly one side vector `(dx, dy)` with `dx > 0, dy >= 0`,
    /// so each square is counted once as tree `p` plus that vector: corners
    /// `q = p + (dx, dy)`, `p + (-dy, dx)` and `q + (-dy, dx)`.
    ///
    /// For fixed `p` and `dy`, as `dx` varies those three corners walk along a
    /// row, a column and a `(+1, +1)` diagonal respectively. Storing every line
    /// as a bitset turns all `dx` at once into `popcount(row & col & diag)`.
    fn rotated_square_count(&self) -> usize {
        dispatch!(self, rotated_square_count_k)
    }

    fn rotated_square_count_k<const K: usize>(&self) -> usize {
        let (w, h) = (self.width, self.height);
        let rows = self.rows::<K>(); // row y, bit x
        let mut cols = vec![[[0; K]; 2]; w]; // column x, bit y
        let mut diags = vec![[[0; K]; 2]; w + h]; // diagonal x - y + h, bit x
        for &(x, y) in &self.trees {
            set(&mut cols[x], y);
            set(&mut diags[x + h - y], x);
        }

        let mut res = 0;
        for &(px, py) in &self.trees {
            // Corner p + (-dy, dx) needs dy <= px; corner q + (-dy, dx) needs
            // py + dy + dx < h; q needs px + dx < w.
            for dy in 0..=px.min(h - 1 - py) {
                let qy = py + dy;
                let q = window(&rows[qy], px);
                let c = window(&cols[px - dy], py);
                let d = window(&diags[px - dy + h - qy], px - dy);
                let mut m: [u64; K] = std::array::from_fn(|i| q[i] & c[i] & d[i]);
                m[0] &= !1; // dx = 0 is p itself
                res += count_below::<K>(m, (h - qy).min(w - px));
            }
        }
        res
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    Some(Grid::from(input).regular_square_count())
}

pub fn part_two(input: &str) -> Option<usize> {
    Some(Grid::from(input).rotated_square_count())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Strips per-line indentation and blank lines so maps can be laid out in source.
    fn grid(s: &str) -> String {
        s.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn test_part_one_one_square_0() {
        let input = grid(
            "
            #...#
            .....
            .....
            .....
            #...#
            ",
        );
        assert_eq!(part_one(&input), Some(1));
    }

    #[test]
    fn test_part_one_one_square_1() {
        let input = grid(
            "
            .#..#
            .....
            .....
            .#..#
            .....
            ",
        );
        assert_eq!(part_one(&input), Some(1));
    }

    #[test]
    fn test_part_one_one_square_2() {
        let input = grid(
            "
            .....
            .....
            .##..
            .##..
            .....
            ",
        );
        assert_eq!(part_one(&input), Some(1));
    }

    #[test]
    fn test_part_one_one_square_3() {
        let input = grid(
            "
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
            ",
        );
        assert_eq!(part_one(&input), Some(1));
    }

    #[test]
    fn test_part_one_two_squares_0() {
        let input = grid(
            "
            #..#
            .##.
            .##.
            #..#
            ",
        );
        assert_eq!(part_one(&input), Some(2));
    }

    #[test]
    fn test_part_one_two_squares_1() {
        let input = grid(
            "
            #...#
            .....
            ..#.#
            .....
            #.#.#
            ",
        );
        assert_eq!(part_one(&input), Some(2));
    }

    #[test]
    fn test_part_one_two_squares_2() {
        let input = grid(
            "
            #...#..
            .......
            ..#...#
            .......
            #...#..
            .......
            ..#...#
            ",
        );
        assert_eq!(part_one(&input), Some(2));
    }

    #[test]
    fn test_part_one_two_squares_3() {
        let input = grid(
            "
            .##..
            .##.#
            .....
            #.##.
            ..##.
            ",
        );
        assert_eq!(part_one(&input), Some(2));
    }

    #[test]
    fn test_part_one_five_squares() {
        let input = grid(
            "
            #.#.#
            .....
            #.#.#
            .....
            #.#.#
            ",
        );
        assert_eq!(part_one(&input), Some(5));
    }

    #[test]
    fn test_part_one_thirty_squares() {
        let input = grid(
            "
            #####
            #####
            #####
            #####
            #####
            ",
        );
        assert_eq!(part_one(&input), Some(30));
    }

    #[test]
    fn test_part_two_one_square_0() {
        let input = grid(
            "
            #...#
            .....
            .....
            .....
            #...#
            ",
        );
        assert_eq!(part_two(&input), Some(1));
    }

    #[test]
    fn test_part_two_one_square_1() {
        let input = grid(
            "
            .#...
            ....#
            .....
            #....
            ...#.
            ",
        );
        assert_eq!(part_two(&input), Some(1));
    }

    #[test]
    fn test_part_two_one_square_2() {
        let input = grid(
            "
            ..#..
            .....
            #...#
            .....
            ..#..
            ",
        );
        assert_eq!(part_two(&input), Some(1));
    }

    #[test]
    fn test_part_two_one_square_3() {
        let input = grid(
            "
            ....#..
            .......
            #......
            .......
            ......#
            .......
            ..#....
            ",
        );
        assert_eq!(part_two(&input), Some(1));
    }

    #[test]
    fn test_part_two_six_squares_0() {
        let input = grid(
            "
            #..#..#
            .......
            .......
            #..#..#
            .......
            .......
            #..#..#
            ",
        );
        assert_eq!(part_two(&input), Some(6));
    }

    #[test]
    fn test_part_two_six_squares_1() {
        let input = grid(
            "
            ..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#..
            ",
        );
        assert_eq!(part_two(&input), Some(6));
    }

    #[test]
    fn test_part_two_five_squares() {
        let input = grid(
            "
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
            ",
        );
        assert_eq!(part_two(&input), Some(5));
    }

    #[test]
    fn test_part_two_one_hundred_ninety_six_squares() {
        let input = grid(
            "
            #######
            #######
            #######
            #######
            #######
            #######
            #######
            ",
        );
        assert_eq!(part_two(&input), Some(196));
    }
}
