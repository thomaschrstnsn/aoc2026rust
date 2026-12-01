use std::collections::HashMap;

advent_of_code::solution!(1);

#[derive(Clone, PartialEq, Eq, Hash, Copy)]
struct Id<const LENGTH: usize> {
    uid: [u8; LENGTH],
}

impl<const LENGTH: usize> std::fmt::Debug for Id<LENGTH> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s: String = self.uid.iter().map(|&b| b as char).collect();
        f.debug_tuple("Id").field(&s).finish()
    }
}

impl<const LENGTH: usize> Id<LENGTH> {
    fn new(uid: [u8; LENGTH]) -> Self {
        Self { uid }
    }

    fn from_str(s: &str) -> Option<Self> {
        let bytes = s.as_bytes();
        if bytes.len() != LENGTH {
            return None;
        }
        let mut uid = [0u8; LENGTH];
        uid.copy_from_slice(bytes);
        Some(Self::new(uid))
    }

    fn from_lines(s: &str) -> Option<Vec<Self>> {
        s.lines().map(Self::from_str).collect()
    }

    fn to_u64(self) -> u64 {
        let s = self.uid.iter().map(|&b| b as char).collect::<String>();
        s.parse::<u64>().expect("should be a number")
    }
}

fn frequency<const LENGTH: usize>(ids: &[Id<LENGTH>]) -> HashMap<Id<LENGTH>, usize> {
    let mut freq = HashMap::with_capacity(ids.len());
    for id in ids {
        freq.entry(*id).and_modify(|count| *count += 1).or_insert(1);
    }
    freq
}

fn most_common<const LENGTH: usize>(freq: HashMap<Id<LENGTH>, usize>) -> Vec<Id<LENGTH>> {
    let mut entries: Vec<(&Id<LENGTH>, &usize)> = freq.iter().collect();
    entries.sort_unstable_by(|a, b| b.1.cmp(a.1));
    entries.into_iter().take(3).map(|(a, _)| *a).collect()
}

fn least_common<const LENGTH: usize>(freq: HashMap<Id<LENGTH>, usize>) -> Vec<Id<LENGTH>> {
    let mut entries: Vec<(&Id<LENGTH>, &usize)> = freq.iter().collect();
    entries.sort_unstable_by(|a, b| a.1.cmp(b.1));
    entries.into_iter().take(3).map(|(a, _)| *a).collect()
}

enum Commonality {
    Least,
    Most,
}

fn solve<const LENGTH: usize>(input: &str, common: Commonality) -> Option<u64> {
    let ids = Id::<LENGTH>::from_lines(input)?;

    let freq = frequency::<LENGTH>(&ids);

    let best = match common {
        Commonality::Most => most_common(freq),
        Commonality::Least => least_common(freq),
    };

    let ids_int = best.into_iter().map(|mc| mc.to_u64()).collect::<Vec<u64>>();

    let res = ids_int.iter().product::<u64>();

    Some(res)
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
}
