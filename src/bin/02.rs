advent_of_code::solution!(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Color {
    Red,
    Violet,
    Blue,
    Green,
    Yellow,
    Orange,
}

#[cfg(test)]
impl Color {
    fn distance_to(&self, other: &Color) -> usize {
        let self_index = match self {
            Color::Red => 0,
            Color::Orange => 1,
            Color::Yellow => 2,
            Color::Green => 3,
            Color::Blue => 4,
            Color::Violet => 5,
        };
        let other_index = match other {
            Color::Red => 0,
            Color::Orange => 1,
            Color::Yellow => 2,
            Color::Green => 3,
            Color::Blue => 4,
            Color::Violet => 5,
        };
        let rollover = if self_index >= other_index { 6 } else { 0 };
        let yeah = (rollover + other_index as isize - self_index as isize).unsigned_abs();
        if yeah > 6 { yeah - 6 } else { yeah }
    }
}

/// Ring index (r=0, o=1, y=2, g=3, b=4, v=5) keyed by `byte & 31`; 0xFF = invalid.
const RING: [u8; 32] = {
    let mut t = [0xFFu8; 32];
    t[(b'r' & 31) as usize] = 0;
    t[(b'o' & 31) as usize] = 1;
    t[(b'y' & 31) as usize] = 2;
    t[(b'g' & 31) as usize] = 3;
    t[(b'b' & 31) as usize] = 4;
    t[(b'v' & 31) as usize] = 5;
    t
};

/// Sort order of `Color` expressed as ring indices: r, v, b, g, y, o.
const SORTED_RING: [u8; 6] = [0, 5, 4, 3, 2, 1];

#[inline(always)]
fn ring(b: u8) -> u8 {
    let i = RING[(b & 31) as usize];
    debug_assert!(i != 0xFF, "Invalid color character: {}", b as char);
    i
}

/// The input is a single line; strip the trailing newline/whitespace.
#[inline(always)]
fn line(input: &str) -> &[u8] {
    input.as_bytes().trim_ascii_end()
}

/// Order-preserving map of colour bytes (r < o < y < g < b < v) using only
/// arithmetic, so the comparison loop below auto-vectorizes.
#[inline(always)]
fn rank(b: u8) -> u8 {
    (b ^ 4).wrapping_mul(87)
}

/// Step distance on the ring is `(next - cur) + 6 * [next <= cur]`, so the
/// sum over a walk starting at red telescopes to
/// `last + 6 * (number of non-increasing steps)`.
#[inline(always)]
fn walk_distance(line: &[u8]) -> usize {
    let Some(&last) = line.last() else {
        return 0;
    };
    let first_wrap = (rank(line[0]) <= rank(b'r')) as usize;
    // Compare each byte with its predecessor; u8 lane accumulators over
    // fixed-size chunks keep the inner loop in SIMD registers.
    let (prev, next) = (&line[..line.len() - 1], &line[1..]);
    let mut wraps = 0usize;
    let (pc, p_rest) = prev.as_chunks::<64>();
    let (nc, n_rest) = next.as_chunks::<64>();
    for (p, n) in pc.iter().zip(nc) {
        let mut acc = [0u8; 64];
        for i in 0..64 {
            acc[i] = (rank(n[i]) <= rank(p[i])) as u8;
        }
        wraps += acc.iter().map(|&x| x as usize).sum::<usize>();
    }
    for (&p, &n) in p_rest.iter().zip(n_rest) {
        wraps += (rank(n) <= rank(p)) as usize;
    }
    ring(last) as usize + 6 * (first_wrap + wraps)
}

/// Occurrences of each colour, indexed by ring position.
#[inline(always)]
fn counts(line: &[u8]) -> [usize; 6] {
    // Count five colours with SIMD-friendly equality sums; the sixth is
    // whatever is left over.
    const COLOURS: [u8; 5] = *b"roygb";
    let mut c = [0usize; 6];
    let (chunks, rest) = line.as_chunks::<64>();
    for chunk in chunks {
        for (k, &colour) in COLOURS.iter().enumerate() {
            let mut acc = [0u8; 64];
            for i in 0..64 {
                acc[i] = (chunk[i] == colour) as u8;
            }
            c[k] += acc.iter().map(|&x| x as usize).sum::<usize>();
        }
    }
    for &b in rest {
        c[ring(b) as usize] += 1;
    }
    c[5] = line.len() - c[..5].iter().sum::<usize>();
    c
}

#[cfg(test)]
fn optimize(input: &str) -> String {
    let c = counts(line(input.trim()));
    let mut out = String::new();
    for &r in &SORTED_RING {
        out.extend(std::iter::repeat_n(b"roygbv"[r as usize] as char, c[r as usize]));
    }
    out
}

impl From<u8> for Color {
    fn from(c: u8) -> Self {
        match c {
            b'r' => Color::Red,
            b'o' => Color::Orange,
            b'y' => Color::Yellow,
            b'g' => Color::Green,
            b'b' => Color::Blue,
            b'v' => Color::Violet,
            _ => panic!("Invalid color character: {}", c as char),
        }
    }
}

impl From<Color> for char {
    fn from(c: Color) -> Self {
        match c {
            Color::Red => 'r',
            Color::Orange => 'o',
            Color::Yellow => 'y',
            Color::Green => 'g',
            Color::Blue => 'b',
            Color::Violet => 'v',
        }
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    Some(walk_distance(line(input)))
}

pub fn part_two(input: &str) -> Option<usize> {
    // Sorted sequence is runs of r, v, b, g, y, o. Each run of n adds n-1
    // wraps (same colour = 6); entering a run adds one wrap unless it is the
    // very first step from red to a non-red colour (the only increasing step).
    let c = counts(line(input));
    let mut prev = 0u8;
    let mut wraps = 0usize;
    for &r in &SORTED_RING {
        let n = c[r as usize];
        if n == 0 {
            continue;
        }
        wraps += (r <= prev) as usize + (n - 1);
        prev = r;
    }
    Some(prev as usize + 6 * wraps)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_distance(from: Color, to: Color, expected: usize) {
        let distance = from.distance_to(&to);
        assert_eq!(
            distance, expected,
            "Distance from {:?} to {:?} should be {}, but got {}",
            from, to, expected, distance
        );
    }

    #[test]
    fn color_distance_to() {
        assert_distance(Color::Red, Color::Red, 6);
        assert_distance(Color::Red, Color::Orange, 1);
        assert_distance(Color::Red, Color::Yellow, 2);
        assert_distance(Color::Red, Color::Green, 3);
        assert_distance(Color::Red, Color::Blue, 4);
        assert_distance(Color::Red, Color::Violet, 5);

        assert_distance(Color::Violet, Color::Blue, 5);
    }

    #[test]
    fn test_part_one_0() {
        let result = part_one("obbvb");
        assert_eq!(result, Some(16));
    }
    #[test]
    fn test_part_one_1() {
        let result = part_one("roygbv");
        assert_eq!(result, Some(11));
    }
    #[test]
    fn test_part_one_2() {
        let result = part_one("vbgyor");
        assert_eq!(result, Some(30));
    }
    #[test]
    fn test_part_one_3() {
        let result = part_one("vvvvvv");
        assert_eq!(result, Some(35));
    }

    fn assert_optimize(input: &str, expected: &str) {
        let result = optimize(input);
        assert_eq!(
            result, expected,
            "Optimize of {} should be {}, but got {}",
            input, expected, result
        );
    }

    #[test]
    fn test_optimize() {
        assert_optimize("rybryb", "rrbbyy");
        assert_optimize("vrvbvg", "rvvvbg");
    }

    #[test]
    fn test_part_two_1() {
        let result = part_two("groovyyoyo");
        assert_eq!(result, Some(55));
    }

    #[test]
    fn test_part_two_2() {
        let result = part_two("roygbvroygbvroygbv");
        assert_eq!(result, Some(103));
    }
}
