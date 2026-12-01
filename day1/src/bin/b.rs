use std::{
    fs::read_to_string,
    path::{Path, PathBuf},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path: PathBuf = std::path::absolute(file!())?
        .parent()
        .unwrap_or(Path::new("."))
        .join(Path::new("../input_a.txt"));
    println!("Path: {:?}", path);
    let content: String = read_to_string(path).expect("Couldn't find specified path");

    let mut elements: Vec<u32> = vec![];

    for line in content.lines() {
        elements.push(line.parse().expect("Could not parse"));
    }

    let mut elements_count: Vec<(usize, u32)> = vec![];

    for element in &elements {
        let count = elements
            .iter()
            .as_ref()
            .iter()
            .filter(|&n| *n == *element)
            .count();

        elements_count.push((count, *element));
    }

    elements_count.sort();
    elements_count.reverse();
    let (_, biggest1) = elements_count.pop().unwrap();
    let (_, mut biggest2) = elements_count.pop().unwrap();

    while biggest2 == biggest1 {
        (_, biggest2) = elements_count.pop().unwrap();
    }

    let (_, mut biggest3) = elements_count.pop().unwrap();

    while biggest3 == biggest2 {
        (_, biggest3) = elements_count.pop().unwrap();
    }

    let result = biggest3 * biggest2 * biggest1;

    println!("{} * {} * {} = {}", biggest1, biggest2, biggest3, result);

    Ok(())
}
