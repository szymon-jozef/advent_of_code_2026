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

fn translate_letter_to_importance(c: char) -> usize {
    match c {
        'r' => 6,
        'v' => 5,
        'b' => 4,
        'g' => 3,
        'y' => 2,
        'o' => 1,
        _ => 0,
    }
}

fn translate_importance_to_letter(i: usize) -> Option<char> {
    match i {
        6 => Some('r'),
        5 => Some('v'),
        4 => Some('b'),
        3 => Some('g'),
        2 => Some('y'),
        1 => Some('o'),
        _ => None,
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let path: &Path = Path::new("./assets/day2/input.txt");
    let contents = read_to_string(path)?;

    // roygbv
    // ^
    // roygbv ->
    // 1. r
    // 2. v
    // 3. b
    // 4. g
    // 5. y
    // 6. o

    let mut importance: Vec<usize> = contents
        .trim()
        .chars()
        .map(|c| translate_letter_to_importance(c))
        .collect();

    importance.sort();
    importance.reverse();
    let result: Vec<char> = importance
        .iter()
        .filter_map(|i| translate_importance_to_letter(*i))
        .collect();

    println!("Result: {:?}", result);

    let mut counter: Counter = Counter::default();

    for character in result {
        counter.go_to_next_char(character);
    }

    println!("Steps: {}", counter.steps);

    Ok(())
}
