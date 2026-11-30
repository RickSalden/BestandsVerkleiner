mod json_models;
use json_models::json_three;
mod helpers;


pub mod Generate_code;
pub mod decode_binary_file;
pub mod bite_to_byte;
pub mod config;
pub mod test;
pub mod calculate_frequencies;
pub mod Build_tree;

use std::collections::HashMap;
use std::io::stdin;
use config::Config;

// Een node in de Huffman-boom






// 4. Huffman-encoding
fn huffman_encoding(word: &str) -> HashMap<char, String> {
    let frequencies = calculate_frequencies::main(word);
    let root = Build_tree::main(&frequencies);

    let mut codes = HashMap::new();

    if let Some(root) = root {
        Generate_code::main(&root, String::new(), &mut codes);
    }

    let complete_group = Generate_code::generate_group(&codes);

    // Zet om naar JSON
    let json = serde_json::to_string_pretty(&complete_group)
        .expect("Kon JSON niet maken");

    // Schrijf naar bestand
    std::fs::write("src/output/json/keys.json", json)
        .expect("Kon keys niet opslaan");

    codes
}

pub fn  main() {
    let word = "lossless is een gerecht en het is lekker";

    let codes = huffman_encoding(word);
    let mut encoded_word = String::new();

    for character in word.chars() {
        if let Some(code) = codes.get(&character) {
            encoded_word.push_str(code);
        }
    }

    println!("Originele tekst: {}", word);
    println!("Huffman-codes:");

    for (character, code) in &codes {
        println!("{}: {}", character, code);
    }

    println!("Encoded tekst: {}", encoded_word);
    std::fs::write("src/output/txt/codes.txt", &encoded_word)
        .expect("Kon bestand niet schrijven");
    let back = bite_to_byte::main(encoded_word);
    println!("Dit is de back: {:?}", back);
    bite_to_byte::bytes_to_bite(back);
    decode_binary_file::main();
}


fn test() -> Config{
    let mut config = Config {
        name: String::new(),
        bin: "".to_string(),
    };
    let free_space = 1;
    let mut i = 0;
    println!("\x1b[1;37mFile compression system\x1b[0m");
    while i < free_space  {
        println!("{}", "\n");
        i += 1;
    }
    let options = vec!["Compress", "Decompress"];
    for (i, option) in options.iter().enumerate() {
        println!("\x1b[1;37m-- {option} [key {}]\x1b[0m", i + 1);
    }



    use std::io::stdin;
    use std::path::Path;

    let mut input = String::new();
    let mut path = String::new();
    'label: loop {
        stdin().read_line(&mut input).unwrap();
        match input.trim() {
            "0" | "1" => break 'label,
            _ => println!("\x1b[1;31mVoer 0 of 1 in\x1b[0m")
        }
    }
    if input.trim() == "0" {
        loop {
            println!("\x1b[1;37mEnter your files his path\x1b[0m");
            stdin().read_line(&mut path).unwrap();
            let path = path.trim();
            let dir_path = Path::new(&path);
            if dir_path.exists() {
                let text = std::fs::read_to_string(dir_path).unwrap();
                config.name = text;
                return config;
            } else {
                println!("\x1b[1;37mPath does not exist\x1b[0m");
            }

        }

    }

    if input.trim() == "1" {
         loop {
            println!("\x1b[1;37mEnter your .bin file his path\x1b[0m");
            stdin().read_line(&mut path).unwrap();
            let path = path.trim();
            let dir_path = Path::new(&path);
            if dir_path.exists() {
                let text = std::fs::read_to_string(dir_path).unwrap();
                config.bin = text;
            } else {
                println!("\x1b[1;37mPath does not exist\x1b[0m");
            }

        }

    }
    return config;



}


