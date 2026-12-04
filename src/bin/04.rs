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

impl Color {
    fn next_color(&self) -> Option<Color> {
        match self {
            Color::Red => Some(Color::Orange),
            Color::Orange => Some(Color::Yellow),
            Color::Yellow => Some(Color::Green),
            Color::Green => Some(Color::Blue),
            Color::Blue => Some(Color::Violet),
            Color::Violet => None,
        }
    }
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Program([Option<Color>; 8]);

impl std::fmt::Display for Program {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for c in self.0.iter() {
            match c {
                Some(color) => write!(f, "{}", char::from(*color))?,
                None => break,
            }
        }
        Ok(())
    }
}

impl Program {
    fn len(&self) -> usize {
        self.0.iter().take_while(|c| c.is_some()).count()
    }

    fn shortest_program(barcode: &str) -> Program {
        let mut program = Program::default();
        for (i, c) in barcode.bytes().enumerate() {
            let reading = BarcodeReading::from(c);
            if let BarcodeReading::Color(color) = reading {
                program.0[i] = Some(color);
            }

            if let Some(matched) = program.iterate_and_match(barcode, i) {
                return matched;
            }
        }

        program
    }

    fn iterate_and_match(&self, barcode: &str, last_index: usize) -> Option<Program> {
        let candidate = *self;
        if candidate.0[0].is_some() && candidate.matches(barcode) {
            return Some(candidate);
        }
        for i in 0..=last_index {
            if candidate.0[i].is_none()
                && let Some(matched) = candidate.iterate_rotate_and_match(barcode, i, last_index)
            {
                return Some(matched);
            }
        }

        None
    }

    fn iterate_rotate_and_match(
        &self,
        barcode: &str,
        wc_index: usize,
        last_index: usize,
    ) -> Option<Program> {
        let mut candidate = *self;
        if let Some(color) = candidate.0[wc_index] {
            let next_color = color.next_color()?;
            candidate.0[wc_index] = Some(next_color);
        } else {
            candidate.0[wc_index] = Some(Color::Red);
        }

        if let Some(matched) = candidate.iterate_rotate_and_match(barcode, wc_index, last_index) {
            return Some(matched);
        }

        candidate.iterate_and_match(barcode, last_index)
    }

    fn matches(&self, barcode: &str) -> bool {
        let mut ip = 0;
        for c in barcode.bytes() {
            let reading = BarcodeReading::from(c);

            if ip == 8 {
                return false;
            }

            let instruction = self.0[ip].unwrap();
            if let BarcodeReading::Color(color) = reading
                && instruction != color
            {
                return false;
            }
            ip += 1;
            if ip < 8 && self.0[ip].is_none() {
                ip = 0;
            }
        }

        true
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    let mut sum = 0;
    for line in input.lines() {
        let program = Program::shortest_program(line);
        sum += program.len();
    }

    Some(sum)
}

pub fn part_two(input: &str) -> Option<usize> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program_from_str(s: &str) -> Program {
        let mut program = Program::default();
        for (i, c) in s.bytes().enumerate() {
            let color = Color::from(c);
            program.0[i] = Some(color);
        }
        program
    }

    #[test]
    fn test_shortest_program() {
        let barcode = "rgbrgbrgbr";
        let program = Program::shortest_program(barcode);
        assert_eq!(program.len(), 3);
        assert_eq!(program, program_from_str("rgb"));
    }

    #[test]
    fn test_shortest_program_with_wildcard_1() {
        let barcode = "o??v???y";
        let program = Program::shortest_program(barcode);
        assert_eq!(program.len(), 5);
    }

    #[test]
    fn test_shortest_program_with_wildcard_2() {
        let barcode = "??bg?v??";
        let program = Program::shortest_program(barcode);
        assert_eq!(program.len(), 4);
    }

    #[test]
    fn test_shortest_program_with_wildcard_3() {
        let barcode = "??b?????";
        let program = Program::shortest_program(barcode);
        assert_eq!(program.len(), 1);
        assert_eq!(program, program_from_str("b"),);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
