advent_of_code::solution!(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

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

pub fn part_one(input: &str) -> Option<usize> {
    let mut current = Color::Red;
    let mut total_distance = 0;
    for b in input.bytes() {
        if b == b'\n' {
            break;
        }
        let next = Color::from(b);
        let distance = current.distance_to(&next);
        total_distance += distance;
        // println!(
        //     "Distance from {:?} to {:?} is {}. Total {}",
        //     current, next, distance, total_distance
        // );
        current = next;
    }
    Some(total_distance)
}

pub fn part_two(input: &str) -> Option<usize> {
    None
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

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
