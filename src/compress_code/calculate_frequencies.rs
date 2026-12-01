use std::collections::HashMap;

pub fn main(word: &str) -> HashMap<char, usize> {
    
    // checks which value is the lowest and makes it bigger
    // and sort it form small to large
    let mut frequencies = HashMap::new();
    for character in word.chars() {
        *frequencies.entry(character).or_insert(0) += 1;
    }

    frequencies
}