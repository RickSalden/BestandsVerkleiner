use crate::json_models::json_byte_map::BytesMap;
use crate::helpers::write_file;

pub fn main(text: String) -> Vec<u8> {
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


    let file_data = serde_json::to_vec(&byte)
        .expect("Kon BytesMap niet omzetten");

    write_file::write_file(
        "../bestand.json".parse().unwrap(),
        String::try_from(file_data).unwrap(),
        "Can not write this file".parse().unwrap());

   
    std::fs::write("bestand.bin", &byte.bytes)
        .expect("Kon bestand niet schrijven");
    byte.bytes
}
pub fn bytes_to_bite()  {
    let keys = std::fs::read_to_string("../bestand.json").expect("kon bestand niet uitlezen");
    let group: BytesMap = serde_json::from_str(&keys).expect("kon json niet uitlezen");
    let mut all_bites = String::from("");
    for byte in group.bytes {
         let bits_terug = format!("{:08b}", byte);
        all_bites.push_str(&bits_terug);
     }
    let lengte = group.bit_length;
    let finish = all_bites.chars().take(lengte).collect::<String>();

}
