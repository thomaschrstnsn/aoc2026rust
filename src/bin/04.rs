advent_of_code::solution!(4);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum BarcodeReading {
    Color(Color),
    Wildcard,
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

impl From<u8> for BarcodeReading {
    fn from(c: u8) -> Self {
        match c {
            b'?' => BarcodeReading::Wildcard,
            _ => BarcodeReading::Color(Color::from(c)),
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

impl From<BarcodeReading> for char {
    fn from(c: BarcodeReading) -> Self {
        match c {
            BarcodeReading::Wildcard => '?',
            BarcodeReading::Color(color) => char::from(color),
        }
    }
}

fn is_valid_guess(size: usize, barcode: &str) -> bool {
    let mut guess = vec![None; size];
    for chunk in barcode.as_bytes().chunks(size) {
        for (slot, &c) in guess.iter_mut().zip(chunk.iter()) {
            let reading = BarcodeReading::from(c);
            if let BarcodeReading::Color(color) = reading {
                if let Some(existing_color) = slot {
                    if *existing_color != color {
                        return false;
                    }
                } else {
                    *slot = Some(color);
                }
            }
        }
    }
    true
}

fn shortest_program_length(barcode: &str) -> usize {
    let mut n = 1;
    while !is_valid_guess(n, barcode) {
        n += 1;
    }
    n
}

pub fn part_one(input: &str) -> Option<usize> {
    let mut sum = 0;
    for line in input.lines() {
        sum += shortest_program_length(line);
    }

    Some(sum)
}

pub fn part_two(input: &str) -> Option<usize> {
    let mut combined = String::with_capacity(input.len());
    for line in input.lines() {
        combined.push_str(line);
    }

    Some(shortest_program_length(&combined))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shortest_program() {
        let barcode = "rgbrgbrgbr";
        assert_eq!(shortest_program_length(barcode), 3);
    }

    #[test]
    fn test_shortest_program_with_wildcard_1() {
        let barcode = "o??v???y";
        assert_eq!(shortest_program_length(barcode), 5);
    }

    #[test]
    fn test_shortest_program_with_wildcard_2() {
        let barcode = "??bg?v??";
        assert_eq!(shortest_program_length(barcode), 4);
    }

    #[test]
    fn test_shortest_program_with_wildcard_3() {
        let barcode = "??b?????";
        assert_eq!(shortest_program_length(barcode), 1);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
