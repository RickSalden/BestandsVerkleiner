use crate::structs::config::Config;
use std::collections::HashMap;
use std::io::stdin;
use std::path::Path;
use std::process::Command;
use crate::{compress_code, main, main2};
use crate::structs::compress;
use crate::structs::decompress;

pub fn test() {
    view_main();

    let mut input = String::new();
    'label: loop {
        stdin().read_line(&mut input).unwrap();
        match input.trim() {
            "0" | "1" => break 'label,
            _ => println!("\x1b[1;31mVoer 0 of 1 in\x1b[0m"),
        }
    }

    if input.trim() == "0" {
       let data = view_compress();
        main2(data);
        println!("\x1b[1;31mBestand is gecompressed\x1b[0m");
        test();

    } else {
        let data = view_decompress();
        let bits = compress_code::bite_to_byte::bytes_to_bite(&data);
        compress_code::decode_binary_file::main(bits, data);
        println!("\x1b[1;31mBestand is degecompressed\x1b[0m");
        test();

    }
}
fn view_decompress() -> decompress::Decompress {
    let mut answers: HashMap<String, String> = HashMap::new();
    let questions = vec![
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
        Command::new("cmd").args(["/c", "cls"]).status().unwrap();
    }
    decompress::Decompress {
        compressed_folder: answers["0"].clone(),
        new_path: answers["1"].clone(),
    }
}
fn view_compress() -> compress::Compress {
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


    }
    compress::Compress {
        current_path: answers["0"].clone(),
        compress_name: answers["1"].clone(),
        new_path: answers["2"].clone(),
    }
}
fn view_main(){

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

}
