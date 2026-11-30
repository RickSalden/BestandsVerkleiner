mod json_models;
mod helpers;
mod view_code;
pub mod structs;
mod compress_code;

use std::collections::HashMap;
use crate::helpers::read_file::read_file;
use crate::structs::compress::Compress;



fn huffman_encoding(word: &str, compress: &Compress) -> HashMap<char, String> {
    let frequencies = compress_code::calculate_frequencies::main(word);
    let root = compress_code::build_tree::main(&frequencies);

    let mut codes = HashMap::new();

    if let Some(root) = root {
        compress_code::generate_code::main(&root, String::new(), &mut codes);
    }

    //let complete_group = compress_code::generate_code::generate_group(&codes);

    let json = serde_json::to_string_pretty(&codes)
        .expect("Kon JSON niet maken");
    let path = &compress.new_path;
    std::fs::write(path.to_owned() +"/keys.json", json)
        .expect("Kon keys niet opslaan");

    codes
}

pub fn main(){
    view_code::view::test();
}
pub fn  main2(compress: Compress) {
    let word = read_file(
        "Can not read this file".parse().unwrap(),
        compress.current_path.clone(),
    );

    let codes = huffman_encoding(&word, &compress);

    let mut encoded_word = String::new();
    let new_path = &compress.new_path;

    for character in word.chars() {
        if let Some(code) = codes.get(&character) {
            encoded_word.push_str(code);
        }
    }

    std::fs::write( new_path.to_owned() +"/codes.txt", &encoded_word)
        .expect("Kon bestand niet schrijven");
    let back = compress_code::bite_to_byte::main(encoded_word, compress);


}



