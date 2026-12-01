use std::collections::HashMap;
use crate::compress_code;
use crate::helpers::read_file::read_file;
use crate::helpers::write_file::write_file;
use crate::structs::compress_info::CompressInfo;

pub fn compress(compress: CompressInfo) {
    let word = read_file(
        "Can not read this file".parse().unwrap(),
        compress.current_path.clone(),
    );

    let frequencies = compress_code::calculate_frequencies::main(&*word);
    let root = compress_code::build_tree::main(&frequencies);

    let mut codes = HashMap::new();

    if let Some(root) = root {
        compress_code::generate_code::main(&root, String::new(), &mut codes);
    }

    let json = serde_json::to_string_pretty(&codes)
        .expect("can not make Json !");
    let path = &compress.new_path;
    std::fs::write(path.to_owned() +"/keys.json", json)
        .expect("Can not save keys.json !");



    let mut encoded_word = String::new();

    for character in word.chars() {
        if let Some(code) = codes.get(&character) {
            encoded_word.push_str(code);
        }
    }


    compress_code::bite_to_byte::main(encoded_word, compress);

}
