use std::{error::Error, fs::read_to_string, path::Path};

// O(n^2)
fn find_minimum(s: &str) -> usize {
    let input: Vec<char> = s.trim().chars().collect();

    for pattern_length in 1..=input.len() {
        let mut required_colors: Vec<Option<char>> = vec![None; pattern_length];
        let mut pattern_works: bool = true;

        for (code_pos, &color) in input.iter().enumerate() {
            if color == '?' {
                continue;
            }

            let pattern_pos: usize = code_pos % required_colors.len();

            match required_colors[pattern_pos] {
                None => {
                    required_colors[pattern_pos] = Some(color);
                }

                Some(req_color) if req_color != color => {
                    pattern_works = false;
                    break;
                }

                _ => {}
            }
        }
        if pattern_works {
            return pattern_length;
        }
    }

    unreachable!("Function will always find some pattern!");
}

fn main() -> Result<(), Box<dyn Error>> {
    let path: &Path = Path::new("./assets/day4/input.txt");
    let content = read_to_string(path)?;

    let input: String = content.replace('\n', "");

    let result: usize = find_minimum(&input);
    println!("Result: {}", result);

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_barcodes_len() {
        assert_eq!(find_minimum("rgbrgbrgbr"), 3);
        assert_eq!(find_minimum("?rv"), 2);
        assert_eq!(find_minimum("o??v???y"), 5);
        assert_eq!(find_minimum("??bg?v??"), 4);
        assert_eq!(find_minimum("??b?????"), 1);
    }
}
