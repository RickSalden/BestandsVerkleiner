use crate::json_models::json_key_references;
use crate::helpers::read_file::read_file;

pub fn main() {

    let mut new_text = String::from("");
    let mut text = read_file(
        "Can not read this file".parse().unwrap(),
        "src/output/txt/codes.txt".parse().unwrap());

    let keys = read_file(
        "Can not read this file".parse().unwrap(),
        "src/output/json/keys.json".parse().unwrap());


    let group: json_key_references::Group = serde_json::from_str(&keys).expect("Can not read this file");

    while !text.is_empty() {
        for x in &group.group {
            if text.starts_with(&x.bites.to_string()) {
                if let Some(_rest) = text.strip_prefix(&x.bites.to_string()) {
                    new_text.push(x.key);
                    text = _rest.to_string();
                    break;
                }
            }
        }
    }
}
