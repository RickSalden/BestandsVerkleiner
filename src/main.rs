mod json_models;
mod helpers;


pub mod generate_code;
pub mod decode_binary_file;
pub mod bite_to_byte;
pub mod config;
pub mod test;
pub mod calculate_frequencies;
pub mod build_tree;

use std::collections::HashMap;
use config::Config;
use std::process::Command;
use std::path::Path;

// Een node in de Huffman-boom






// 4. Huffman-encoding
fn huffman_encoding(word: &str) -> HashMap<char, String> {
    let frequencies = calculate_frequencies::main(word);
    let root = build_tree::main(&frequencies);

    let mut codes = HashMap::new();

    if let Some(root) = root {
        generate_code::main(&root, String::new(), &mut codes);
    }

    let complete_group = generate_code::generate_group(&codes);

    let json = serde_json::to_string_pretty(&complete_group)
        .expect("Kon JSON niet maken");

    std::fs::write("src/output/json/keys.json", json)
        .expect("Kon keys niet opslaan");

    codes
}

pub fn  main() {
    test();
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
    let back = bite_to_byte::main(encoded_word);

    bite_to_byte::bytes_to_bite();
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
        println!("\x1b[1;37m-- {option} [key {}]\x1b[0m", i);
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

        let questions = vec![
            "Enter yours file his path",
            "Enter the name of the compressed file",
            "Enter the path to store the file"
        ];





        loop {
            println!("\x1b[1;37mEnter your files his path\x1b[0m");
            stdin().read_line(&mut path).unwrap();
            let path = path.trim();
            let dir_path = Path::new(&path);
            if dir_path.exists() {
                let text = std::fs::read_to_string(dir_path).unwrap();
                config.name = text;
                break;
            } else {
                println!("\x1b[1;37mPath does not exist\x1b[0m");
            }

        }

    }

    let questions = vec![
        "Enter your file path:",
        "Enter the name of the compressed file:",
        "Enter the path to store the file:",
    ];

    let mut answers: HashMap<String, String> = HashMap::new();

    for (i, question ) in questions.iter().enumerate() {
        loop {
            println!("\x1b[1;37m{}\x1b[0m", question);

            let mut input = String::new();
            stdin().read_line(&mut input).unwrap();

            let input = input.trim();

            if !input.is_empty() {
                answers.insert(i.to_string(), input.to_string());
                break;
            }



            println!("Invalid input");
        }
        Command::new("cmd")
            .args(["/c", "cls"])
            .status()
            .unwrap();


    }
    let file_path = Path::new(&answers["0"]);
    let new_path = Path::new(&answers["2"]);

    if !file_path.exists(){
        println!("FilePath exists");
    }


    if !new_path.is_dir(){
        println!("newFile  exists");
    }





    println!("{:#?}", answers);

    if input.trim() == "1" {

        let questions = vec![
            "Enter your compressed folders path:",
            "Decompress to this folder:"

        ];

        for (i, question) in questions.iter().enumerate() {
            loop {
                println!("\x1b[1;37m{}\x1b[0m", question);

                let mut input = String::new();
                stdin().read_line(&mut input).unwrap();

                let input = input.trim();

                if !input.is_empty() {
                    answers.insert(i.to_string(), input.to_string());
                    break;
                }

                println!("Invalid input");
            }
            Command::new("cmd")
                .args(["/c", "cls"])
                .status()
                .unwrap();

        }





    }
    return config;
}


