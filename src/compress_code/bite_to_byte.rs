use crate::json_models::json_byte_map::BytesMap;
use crate::helpers::write_file;
use crate::structs::compress::Compress;
use crate::structs::decompress::Decompress;

pub fn main(text: String, compress: Compress) -> Vec<u8> {
    let len = text.len();
    let bits = text;

    let mut bytes: Vec<u8> = Vec::new();
    for chunk in bits.as_bytes().chunks(8) {
        let mut part = String::from_utf8(chunk.to_vec()).unwrap();

        while part.len() < 8 {
            part.push('0');
        }

        let byte = u8::from_str_radix(&part, 2).unwrap();


        bytes.push(byte);
    }

    let byte = BytesMap {
        bit_length: len,
        bytes,
    };


    let file_data = serde_json::to_vec(&byte.bit_length)
        .expect("Kon BytesMap niet omzetten");

    let data = compress.new_path;
    write_file::write_file(
        data.to_owned() +"/bestand.json",
        String::try_from(file_data).unwrap(),
        "Can not write this file".parse().unwrap());

   
    std::fs::write(data.to_owned()+"/bestand.bin", &byte.bytes)
        .expect("Kon bestand niet schrijven");
    byte.bytes
}
pub fn bytes_to_bite(compress: &Decompress) -> String {
    // Lees de ruwe bytes uit het .bin-bestand
    let bytes = std::fs::read(
        compress.compressed_folder.to_owned() + "/bestand.bin"
    ).expect("Kon bin-bestand niet uitlezen");

    // Lees alleen de metadata
    let json = std::fs::read_to_string(
        compress.compressed_folder.to_owned() + "/bestand.json"
    ).expect("Kon metadata niet uitlezen");

    let metadata: serde_json::Value = serde_json::from_str(&json)
        .expect("Kon JSON niet omzetten");

    let bit_length = metadata
        .as_u64()
        .expect("Kon bit_length niet uitlezen") as usize;

    // Zet bytes terug naar bits
    let mut all_bites = String::new();

    for byte in bytes {
        all_bites.push_str(&format!("{:08b}", byte));
    }

    // Verwijder de opvulnullen
    all_bites.chars()
        .take(bit_length)
        .collect::<String>()
}
