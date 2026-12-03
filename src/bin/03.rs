advent_of_code::solution!(3);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Ground,
    Tree,
}

#[derive(Debug)]
struct Grid {
    cells: Vec<Cell>,
    width: usize,
    height: usize,
}

impl From<&str> for Grid {
    fn from(s: &str) -> Self {
        let cells = s
            .lines()
            .flat_map(|line| {
                line.chars().map(|c| match c {
                    '.' => Cell::Ground,
                    '#' => Cell::Tree,
                    _ => panic!("Invalid character in input: {}", c),
                })
            })
            .collect::<Vec<_>>();
        let width = s.lines().next().unwrap().len();
        let height = s.lines().count();
        Self {
            cells,
            width,
            height,
        }
    }
}

impl Grid {
    fn is_tree(&self, c: Coord) -> bool {
        if c.x >= self.width || c.y >= self.height {
            return false;
        }
        let index = c.y * self.width + c.x;
        matches!(self.cells[index], Cell::Tree)
    }

    fn regular_square_count(&self) -> usize {
        let mut res = 0;

        for x in 0..self.width {
            for y in 0..self.height {
                let max_x = self.width - x;
                let max_y = self.height - y;
                let max_size = max_x.min(max_y);
                for size in 1..max_size {
                    let top_right = Coord { x: x + size, y };
                    let btm_left = Coord { x, y: y + size };
                    let btm_right = Coord {
                        x: x + size,
                        y: y + size,
                    };

                    if self.is_tree(Coord { x, y })
                        && self.is_tree(top_right)
                        && self.is_tree(btm_left)
                        && self.is_tree(btm_right)
                    {
                        res += 1;
                    }
                }
            }
        }

        res
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Coord {
    x: usize,
    y: usize,
}

pub fn part_one(input: &str) -> Option<usize> {
    let grid = Grid::from(input);

    Some(grid.regular_square_count())
}

pub fn part_two(input: &str) -> Option<usize> {
    None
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
}
