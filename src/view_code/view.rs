use std::collections::HashMap;
use std::io::stdin;
use crate::compress_code::start_decompress;
use crate::compress_code::start_compress;

use crate::helpers::clean_terminal::clean;
use crate::structs::compress_info;
use crate::structs::decompress_info;

pub fn main() {
   let input =  view_main();
    if input.trim() == "0" {
       let data = view_compress();
        start_compress::compress(data);
        clean();
        println!("\x1b[1;31m file is compressed !\x1b[0m");
        main();

    } else {
        let data = view_decompress();
        start_decompress::decompress(data);
        clean();
        println!("\x1b[1;31m file is decompressed\x1b[0m");
        main();
    }
}
fn view_decompress() -> decompress_info::DecompressInfo {
    let mut answers: HashMap<String, String> = HashMap::new();
    let questions = vec![
        "Enter a new name for your file:",
        "Enter your compressed folders path:",
        "Decompress to this folder:",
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
       clean();
    }
    decompress_info::DecompressInfo {
        new_filename: answers["0"].clone(),
        compressed_folder: answers["1"].clone(),
        new_path: answers["2"].clone(),
    }
}
fn view_compress() -> compress_info::CompressInfo {
    let questions = vec![
        "Enter your file path:",
        "Enter the name of the compressed file:",
        "Enter the path to store the file:",
    ];

    let mut answers: HashMap<String, String> = HashMap::new();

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
        }

    clean();
    }
    compress_info::CompressInfo {
        current_path: answers["0"].clone(),
        compress_name: answers["1"].clone(),
        new_path: answers["2"].clone(),
    }
}
fn view_main() -> String{

    let free_space = 1;
    let mut i = 0;
    println!("\x1b[1;37mFile compression system\x1b[0m");
    while i < free_space {
        println!("{}", "\n");
        i += 1;
    }
    let options = vec!["Compress", "Decompress"];
    for (i, option) in options.iter().enumerate() {
        println!("\x1b[1;37m-- {option} [key {}]\x1b[0m", i);
    }

    let mut input = String::new();
    'label: loop {
        stdin().read_line(&mut input).unwrap();
        clean();
        match input.trim() {
            "0" | "1" => break 'label,
            _ => println!("\x1b[1;31m you only can punt a 0 or 1 in\x1b[0m"),

        }
    }
    input

}
