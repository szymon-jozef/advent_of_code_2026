use std::{error::Error, fs::read_to_string, path::Path};

const TREE_SYMBOL: char = '#';

#[derive(Debug)]
struct Counter {
    content: Vec<Vec<char>>,
    width: usize,
    height: usize,
}

impl Counter {
    pub fn new(content: &str) -> Self {
        let mut x: Vec<Vec<char>> = vec![];
        for line in content.trim().lines() {
            if line.is_empty() {
                continue;
            }

            x.push(line.chars().collect());
        }

        let width = x[0].len();
        let height = x.len();

        Self {
            content: x,
            width,
            height,
        }
    }

    fn is_square(&self, x: usize, y: usize, side: usize) -> bool {
        if self.content[y][x] != TREE_SYMBOL || side == 0 {
            return false;
        }

        return self.content[y + side][x] == TREE_SYMBOL
            && self.content[y][x + side] == TREE_SYMBOL
            && self.content[y + side][x + side] == TREE_SYMBOL;
    }

    fn count_squares_for_position(&self, x: usize, y: usize) -> usize {
        let max_side: usize = std::cmp::min(self.width - x, self.height - y);
        let mut squares_amount = 0;

        for i in 1..max_side {
            let vec_x = (i, 0);
            let vec_y = (0, i);

            if self.is_square(x, y, i) {
                squares_amount += 1;
            }
        }

        squares_amount
    }

    pub fn count_all(&self) -> usize {
        let mut squares_amount = 0;

        for x in 0..(self.width - 1) {
            for y in 0..(self.height - 1) {
                squares_amount += self.count_squares_for_position(x, y);
            }
        }

        squares_amount
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let path: &Path = Path::new("./assets/day3/input.txt");
    let content: String = read_to_string(path)?;

    let counter = Counter::new(&content);

    println!("Result: {}", counter.count_all());

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_input(input: &str, expected: usize) {
        let counter: Counter = Counter::new(input);
        let result = counter.count_all();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_counting_one_square() {
        test_input(
            "#...#
.....
.....
.....
#...#
",
            1,
        );

        test_input(
            ".#..#
.....
.....
.#..#
.....
",
            1,
        );

        test_input(
            ".....
.....
.##..
.##..
.....
        ",
            1,
        );

        test_input(
            " #.###
.##.#
##.##
.#.#.
.##.#
            ",
            1,
        );
    }

    #[test]
    fn test_multiple_squares() {
        test_input(
            "#..#
.##.
.##.
#..#",
            2,
        );

        test_input(
            "#...#
.....
..#.#
.....
#.#.#",
            2,
        );

        test_input(
            "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
            2,
        );

        test_input(
            "#.#.#
.....
#.#.#
.....
#.#.#",
            5,
        );

        test_input(
            " #####
#####
#####
#####
#####
                ",
            30,
        );
    }
}
