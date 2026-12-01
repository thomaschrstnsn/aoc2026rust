advent_of_code::solution!(1);

const SLOTS: usize = 1000;

fn count<const LENGTH: usize>(input: &str) -> Option<[u16; SLOTS]> {
    const { assert!(LENGTH <= 3, "counts array holds at most 3-digit ids") };
    let mut counts = [0u16; SLOTS];
    for bytes in input.as_bytes().split(|&b| b == b'\n') {
        if bytes.is_empty() {
            continue;
        }
        if bytes.len() != LENGTH {
            return None;
        }
        let mut id = 0usize;
        for &b in bytes {
            if !b.is_ascii_digit() {
                return None;
            }
            id = id * 10 + (b - b'0') as usize;
        }
        counts[id] += 1;
    }
    Some(counts)
}

enum Commonality {
    Least,
    Most,
}

/// The 3 ids whose counts rank best under `better`, scanning ids in ascending
/// order. `better` is strict, so on equal counts the smaller id keeps its place.
/// Ids with a count of 0 are absent from the input and never selected.
fn top3(counts: &[u16; SLOTS], better: impl Fn(u16, u16) -> bool) -> Option<[usize; 3]> {
    let mut best: [Option<(usize, u16)>; 3] = [None; 3];
    for (id, &c) in counts.iter().enumerate() {
        if c == 0 {
            continue;
        }
        // Insert before the first slot this count strictly beats (or the first
        // empty slot), shifting the rest down so displaced entries keep their order.
        if let Some(i) = best
            .iter()
            .position(|slot| slot.is_none_or(|(_, cur)| better(c, cur)))
        {
            best[i..].rotate_right(1);
            best[i] = Some((id, c));
        }
    }
    let [Some(a), Some(b), Some(c)] = best else {
        return None;
    };
    Some([a.0, b.0, c.0])
}

fn solve<const LENGTH: usize>(input: &str, common: Commonality) -> Option<u64> {
    let counts = count::<LENGTH>(input)?;
    let ids = match common {
        Commonality::Most => top3(&counts, |a, b| a > b),
        Commonality::Least => top3(&counts, |a, b| a < b),
    }?;
    Some(ids.iter().map(|&id| id as u64).product())
}

pub fn part_one(input: &str) -> Option<u64> {
    solve::<3>(input, Commonality::Most)
}

pub fn part_two(input: &str) -> Option<u64> {
    solve::<3>(input, Commonality::Least)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = solve::<2>(
            &advent_of_code::template::read_file("examples", DAY),
            Commonality::Most,
        );
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = solve::<2>(
            &advent_of_code::template::read_file("examples", DAY),
            Commonality::Least,
        );
        assert_eq!(result, Some(193050));
    }

    #[test]
    fn ties_at_cutoff_prefer_smaller_id() {
        // 50 x3; 40, 30, 20 x2 (tie for 2nd/3rd); 10 x1
        let input = "50\n40\n30\n20\n50\n40\n30\n20\n50\n10\n";
        assert_eq!(solve::<2>(input, Commonality::Most), Some(50 * 20 * 30));
    }

    #[test]
    fn least_common_ignores_absent_ids() {
        // 11 x1, 12 x1, 13 x2, 14 x3; ids 00..=10 never appear
        let input = "11\n12\n13\n13\n14\n14\n14";
        assert_eq!(solve::<2>(input, Commonality::Least), Some(11 * 12 * 13));
    }
}
