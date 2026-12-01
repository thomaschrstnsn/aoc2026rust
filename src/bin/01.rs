use std::collections::HashMap;

advent_of_code::solution!(1);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
struct Id<const LENGTH: usize> {
    uid: [u8; LENGTH],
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

#[derive(Debug, Clone, PartialEq, Eq)]
struct MostCommon<const LENGTH: usize> {
    id: Id<LENGTH>,
    count: usize,
}

impl<const LENGTH: usize> MostCommon<LENGTH> {
    fn new(id: Id<LENGTH>, count: usize) -> Self {
        Self { id, count }
    }

    fn update<const SIZE: usize>(winners: &mut [Self; SIZE], new: MostCommon<LENGTH>) {
        let iter = 0..SIZE;
        for i in iter {
            if new.count > winners[i].count {
                winners[i] = new;
                break;
            }
        }
    }
}


fn frequency_top3<const LENGTH: usize>(ids: &[Id<LENGTH>]) -> [MostCommon<LENGTH>;3] {
    let mut freq = HashMap::new();
    let mut mcs = [ MostCommon::<LENGTH>::new(Id::new([0u8; LENGTH]), 0), MostCommon::<LENGTH>::new(Id::new([0u8; LENGTH]), 0), MostCommon::<LENGTH>::new(Id::new([0u8; LENGTH]), 0)];
    for id in ids {
        let x = freq.entry(id).and_modify(|count| *count += 1).or_insert(1);
        let mc = MostCommon::new(*id, *x);
        MostCommon::update(&mut mcs,mc);
    }
    mcs
}

pub fn part_one(input: &str) -> Option<u64> {
    let ids = Id::<3>::from_lines(input)?;

    let freq = frequency_top3(&ids);

    let ids_int = freq.iter().map(|mc| {
        mc.id.to_u64()
    }).collect::<Vec<u64>>();

    let res = ids_int.iter().product::<u64>();

    Some(res)
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
