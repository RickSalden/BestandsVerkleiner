use crate::helpers::create_path::create_path;
use crate::helpers::read_file::{read_file, read_file_bytes};
use crate::json_models::json_byte_map::BytesMap;
use crate::helpers::write_file;
use crate::structs::compress_info::CompressInfo;
use crate::structs::decompress_info::DecompressInfo;

pub fn main(text: String, compress: CompressInfo) -> Vec<u8> {

    // makes from each 8 bits one byte
    // he saves te bytes in the vec
    let mut bytes: Vec<u8> = Vec::new();
    for chunk in text.as_bytes().chunks(8) {
        let mut part = String::from_utf8(chunk.to_vec()).unwrap();
        while part.len() < 8 {
            part.push('0');
        }
        let byte = u8::from_str_radix(&part, 2).unwrap();
        bytes.push(byte);
    }


    // convert the bytes
    // to a different value
    let byte = BytesMap { bit_length: text.len(), bytes, };
    let file_data = serde_json::to_vec(&byte.bit_length)
        .expect("Can not compare this !");


    // Write a new file with the original
    // numbers of bits for example 8112
    // Write a .bin file with the bytes
    let data = compress.new_path;
    create_path(
        "Can not make this folder".parse().unwrap(),
        data.to_owned() + &*compress.compress_name.to_owned()
    );

    write_file::write_file(
        data.to_owned() + &*compress.compress_name.to_owned() + "/biteLengte.json",
        String::try_from(file_data).unwrap(),
        "Can not write this file !".parse().unwrap(),
    );

    write_file::write_u8_file(
        data.to_owned() + &*compress.compress_name.to_owned() +"/compressed.bin",
        byte.bytes.clone(),
        "Can not write this file !".parse().unwrap(),
    );

    byte.bytes
}
pub fn bytes_to_bite(compress: &DecompressInfo) -> String {

    // Reads al the file
    // and saves them in their variable
    let bytes = read_file_bytes(
        "Can not read this .bin file !".parse().unwrap(),
        compress.compressed_folder.to_owned() + "/compressed.bin"
    );

    let json = read_file(
        "Can not read this .json file !".parse().unwrap(),
        compress.compressed_folder.to_owned() + "/biteLengte.json"
    );

    let data: serde_json::Value = serde_json::from_str(&json)
        .expect("Can not convert this json !");


    // makes from the bytes bites again
    // and return them
    let bit_length = data
        .as_u64()
        .expect("Can not convert this !") as usize;

    let mut all_bites = String::new();

    for byte in bytes {
        all_bites.push_str(&format!("{:08b}", byte));
    }

    all_bites.chars()
        .take(bit_length)
        .collect::<String>()
}
