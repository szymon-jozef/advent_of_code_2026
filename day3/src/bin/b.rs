use std::{error::Error, fs::read_to_string, path::Path};

const TREE_SYMBOL: char = '#';

type Vec2 = (isize, isize);

fn add_vec(a: Vec2, b: Vec2) -> Vec2 {
    (a.0 + b.0, a.1 + b.1)
}

fn rotate90_vec(a: Vec2) -> Vec2 {
    (-a.1, a.0)
}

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

    fn is_tree(&self, (x, y): Vec2) -> bool {
        x >= 0
            && y >= 0
            && (x as usize) < self.width
            && (y as usize) < self.height
            && self.content[y as usize][x as usize] == TREE_SYMBOL
    }

    fn is_square(&self, p1: Vec2, v: Vec2) -> bool {
        let rotated = rotate90_vec(v);

        let p2 = add_vec(p1, v);
        let p3 = add_vec(p1, rotated);
        let p4 = add_vec(p2, rotated);

        [p1, p2, p3, p4].iter().all(|&tree| self.is_tree(tree))
    }

    fn count_squares_for_position(&self, x: usize, y: usize) -> usize {
        let max_side: usize = self.width;
        let p: Vec2 = (x as isize, y as isize);
        let mut squares_amount = 0;

        if !self.is_tree(p) {
            return 0;
        }

        for i in 1..max_side {
            let vec_x = (i, 0);
            let vec_y = (0, i);

            for j in 0..max_side {
                if self.is_square(p, (i as isize, j as isize)) {
                    squares_amount += 1;
                }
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
#...#",
            1,
        );

        test_input(
            ".#...
....#
.....
#....
...#.",
            1,
        );

        test_input(
            "..#..
.....
#...#
.....
..#..",
            1,
        );

        test_input(
            "....#..
.......
#......
.......
......#
.......
..#....",
            1,
        );
    }

    #[test]
    fn test_multiple_squares() {
        test_input(
            "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
            6,
        );

        test_input(
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
            6,
        );

        test_input(
            "#.###
.##.#
##.##
.#.#.
.##.#",
            5,
        );

        test_input(
            "#######
#######
#######
#######
#######
#######
#######",
            196,
        );
    }
}
