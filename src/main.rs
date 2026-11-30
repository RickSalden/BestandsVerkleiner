mod json_models;
mod helpers;
mod view_code;
pub mod structs;
mod compress_code;

use std::collections::HashMap;



fn huffman_encoding(word: &str) -> HashMap<char, String> {
    let frequencies = compress_code::calculate_frequencies::main(word);
    let root = compress_code::build_tree::main(&frequencies);

    let mut codes = HashMap::new();

    if let Some(root) = root {
        compress_code::generate_code::main(&root, String::new(), &mut codes);
    }

    let complete_group = compress_code::generate_code::generate_group(&codes);

    let json = serde_json::to_string_pretty(&complete_group)
        .expect("Kon JSON niet maken");

    std::fs::write("src/output/json/keys.json", json)
        .expect("Kon keys niet opslaan");

    codes
}

pub fn  main() {
    view_code::view::test();
    let word = "lossless is een gerecht en het is lekker";

    let codes = huffman_encoding(word);
    let mut encoded_word = String::new();

    for character in word.chars() {
        if let Some(code) = codes.get(&character) {
            encoded_word.push_str(code);
        }
    }

    std::fs::write("src/output/txt/codes.txt", &encoded_word)
        .expect("Kon bestand niet schrijven");
    let back = compress_code::bite_to_byte::main(encoded_word);

    compress_code::bite_to_byte::bytes_to_bite();
    compress_code::decode_binary_file::main();
}



