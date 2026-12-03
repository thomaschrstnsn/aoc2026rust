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
                if !self.is_tree(Coord { x, y }) {
                    continue;
                }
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

                    if self.is_tree(top_right) && self.is_tree(btm_left) && self.is_tree(btm_right)
                    {
                        res += 1;
                    }
                }
            }
        }

        res
    }

    fn rotated_coord_top_right(c: Coord, size: usize, rot: usize) -> Option<Coord> {
        let x = (c.x + size).checked_sub(rot)?;
        let y = c.y + rot;
        Some(Coord { x, y })
    }

    fn rotated_coord_btm_left(c: Coord, size: usize, rot: usize) -> Option<Coord> {
        let x = c.x.checked_sub(rot)?;
        let y = (c.y + size).checked_sub(rot)?;
        Some(Coord { x, y })
    }

    fn rotated_coord_btm_right(c: Coord, size: usize, rot: usize) -> Option<Coord> {
        let x = (c.x + size).checked_sub(rot * 2)?;
        let y = c.y + size;
        Some(Coord { x, y })
    }

    fn rotated_square_count(&self) -> usize {
        let mut res = 0;

        for y in 0..self.height {
            for x in 0..self.width {
                let here = Coord { x, y };
                if !self.is_tree(here) {
                    continue;
                }

                let max_x = self.width - x;
                let max_y = self.height - y;
                let max_size = max_x.max(max_y);
                for size in 1..max_size {
                    for rot in 0..size {
                        let top_right = Self::rotated_coord_top_right(Coord { x, y }, size, rot);

                        if let Some(top_right) = top_right
                            && self.is_tree(top_right)
                        {
                            let btm_left = Self::rotated_coord_btm_left(Coord { x, y }, size, rot);
                            if let Some(btm_left) = btm_left
                                && self.is_tree(btm_left)
                            {
                                let btm_right =
                                    Self::rotated_coord_btm_right(Coord { x, y }, size, rot);
                                if let Some(btm_right) = btm_right
                                    && self.is_tree(btm_right)
                                {
                                    res += 1;
                                }
                            }
                        }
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

impl std::fmt::Display for Coord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.x, self.y)
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    let grid = Grid::from(input);

    Some(grid.regular_square_count())
}

pub fn part_two(input: &str) -> Option<usize> {
    let grid = Grid::from(input);

    Some(grid.rotated_square_count())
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
