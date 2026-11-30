use std::collections::HashMap;

pub fn main(word: &str) -> HashMap<char, usize> {
    let mut frequencies = HashMap::new();

    for character in word.chars() {
        *frequencies.entry(character).or_insert(0) += 1;
    }

    frequencies
}