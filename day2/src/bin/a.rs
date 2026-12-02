use std::{error::Error, fs::read_to_string, path::Path};

struct Counter {
    base: String,
    cursor: usize,
    steps: usize,
}

impl Default for Counter {
    fn default() -> Self {
        Self {
            base: "roygbv".to_string(),
            cursor: 0,
            steps: 0,
        }
    }
}

impl Counter {
    pub fn go_to_next_char(&mut self, c: char) -> Option<usize> {
        if !self.base.contains(c) {
            eprintln!("Warning: {} is not in the base string!", c);
            return None;
        }

        // roygbv | y
        //
        // roygbv
        // ^
        // roygbv | v
        //   ^
        // roygbv (5 - 2) = 3
        //      ^
        // roygbv | o
        //      ^
        // roygbv (5 - 1) = 3
        //  ^
        //
        // roygbv | v
        //      ^

        // vbgyor - input
        //
        // roygbv | v
        // ^
        // roygbv found_pos = 5, cursor = 0,  step = abs(0 - 5) = 5
        //      ^
        // roygbv | b
        //      ^
        // roygbv found_pos = 4, cursor = 5, step = abs(4 - 5) + 4 = 1 + 4 = 5
        //     ^
        // roygbv | y
        //     ^
        // roygbv found_pos = 2, cursor = 4, step = abs(4 - 2) + 2 = 4
        //   ^
        // roygbv | o
        //   ^
        // roygbv, found_pos = 1, cursor = 2, step = abs(1 - 2) + 1 = 2
        //  ^
        //
        let len: usize = self.base.len();

        let Some(found_pos) = self.base.find(c) else {
            eprintln!("Position of {} not found", c);
            return None;
        };

        let mut step = (len + found_pos - self.cursor) % len;

        if step == 0 {
            step = len;
        }

        self.cursor = found_pos;
        self.steps += step;

        Some(step)
    }

    #[allow(dead_code)]
    pub fn reset(&mut self) {
        self.steps = 0;
        self.cursor = 0;
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut counter: Counter = Counter::default();

    let path: &Path = Path::new("./assets/day2/input.txt");
    let contents = read_to_string(path)?;

    for character in contents.trim().chars() {
        if let Some(current_step) = counter.go_to_next_char(character) {
            println!("Current step: {}", current_step);
        } else {
            eprintln!("Couldn't get step from: {}", character);
        }
    }

    println!("Sum: {}", counter.steps);

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    pub fn test_counter() {
        let mut counter: Counter = Counter::default();
        let s1: String = "roygbv".to_string();

        for char in s1.chars() {
            counter.go_to_next_char(char);
        }

        assert_eq!(counter.steps, 11);

        counter.reset();
        let s2: String = "vbgyor".to_string();
        for char in s2.chars() {
            counter.go_to_next_char(char);
        }

        assert_eq!(counter.steps, 30);

        counter.reset();
        let s3: String = "vvvvvv".to_string();
        for char in s3.chars() {
            counter.go_to_next_char(char);
        }

        assert_eq!(counter.steps, 35);
    }
}
