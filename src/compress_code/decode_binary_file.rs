use crate::json_models::json_key_references;
use crate::helpers::read_file::read_file;
use crate::structs::decompress::Decompress;
use std::collections::HashMap;
use crate::helpers::write_file::write_file;

pub fn main(bits: String, decompress: Decompress) {

    let mut new_text = String::from("");
    let mut text = bits;

    let keys = read_file(
        "Can not read this file".parse().unwrap(),
        decompress.compressed_folder.to_owned() + "/keys.json");


    let group: HashMap<char, String> = serde_json::from_str(&keys).expect("Can not read this file");

    while !text.is_empty() {
        let mut found = false;

        for (key, bites) in &group {
            if let Some(rest) = text.strip_prefix(bites) {
                new_text.push(*key);
                text = rest.to_string();
                found = true;
                break;
            }
        }

        if !found {
            panic!("Geen overeenkomstige Huffman-code gevonden!");
        }
    }
    println!("{}", new_text);
    let ext = "test.md";
    let path = decompress.new_path;
    write_file(path + ext, new_text, "Can not write this file".parse().unwrap());
}
