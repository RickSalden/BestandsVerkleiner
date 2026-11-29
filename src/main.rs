mod json_models;
use json_models::json_three;
use std::io;


pub mod make_bytes;
pub mod decode_binary_file;
pub mod bite_to_byte;
pub mod config;

use std::collections::HashMap;
use std::io::stdin;
use std::process::exit;
use config::Config;

fn main() {

    let mut letters: Vec<String> = Vec::new();
    let fun = test();
    let test_text = &fun.name;
    for letter in test_text.chars() {
        letters.push(letter.to_string());
    }

    let mut frequent_map = HashMap::new();
    for letter in letters.iter() {
        let many_numbers = letters.iter().filter(|&x| x == letter).count();

        frequent_map.insert(letter, many_numbers.to_string());
    }
    let mut frequent_vec: Vec<_> = frequent_map.iter().collect();
    frequent_vec.sort_by_key(|item| item.1);

    let mut values: Vec<i32> = Vec::new();
    let mut keys: Vec<String> = Vec::new();
    for (key, value) in frequent_vec.iter() {
        values.push(value.parse::<i32>().unwrap());
        keys.push(key.to_string());
    }

    let numbers_of_values = values.len() - 1;
    let mut result: Vec<i32> = Vec::new();
    let mut complete_branches = json_three::CompleteBranches {
        branches: Vec::new(),
    };

    let mut used_keys: Vec<String> = Vec::new();
    for (i, _) in values.iter().enumerate() {
        if i < numbers_of_values {
            if result.is_empty() {

                let first_value = values[i];
                let second_value = values[i + 1];
                let info_left_branch = json_three::LeftBranch {
                    value: first_value,
                    key: get_key_or_none(&*keys[i], &mut used_keys),
                    has_relation: false,
                    binary: 0
                };
                used_keys.push(keys[i].to_string());
                let info_right_branch = json_three::RightBranch {
                    value: second_value,
                    key: get_key_or_none(&*keys[i + 1], &mut used_keys),
                    has_relation: false,
                    binary: 1
                };

                used_keys.push(keys[i + 1].to_string());
                let complete_branch = json_three::CompleteBranch {
                    value: first_value + second_value,
                    right_branch: vec![info_right_branch],
                    left_branch: vec![info_left_branch],
                };

                complete_branches.branches.push(complete_branch);

                result.push(first_value + second_value);
            }else {
               let third_value = values[i + 1];
               let final_result = third_value + result[0];


                let info_right_branch = json_three::RightBranch {
                    value: result[0],
                    key: get_key_or_none(&*keys[i], &mut used_keys),
                    has_relation: true,
                    binary: 1

                };

                used_keys.push(keys[i].to_string());
                let info_left_branch = json_three::LeftBranch {
                    value: third_value,
                    key: get_key_or_none(&*keys[i + 1], &mut used_keys),
                    has_relation: false,
                    binary: 0
                };
                used_keys.push(keys[i + 1].to_string());
                let complete_branch = json_three::CompleteBranch {
                    value: result[0] + third_value,
                    right_branch: vec![info_right_branch],
                    left_branch: vec![info_left_branch],
                };

                complete_branches.branches.push(complete_branch);


                result.remove(0);
                result.push(final_result);
            }

        }

    }
    complete_branches.branches.reverse();
    let json = serde_json::to_string_pretty(&complete_branches).unwrap();
    let file_name = "src/output/json/Structure.json".to_string();
    std::fs::write(file_name, json).expect("TODO: panic message");

    make_bytes::make_byte(&fun);
    bite_to_byte::main();
}
fn get_key_or_none(key: &str, used_keys: &mut Vec<String>) -> String {
    if used_keys.contains(&key.to_string()) {
        "none".to_string()
    } else {
        used_keys.push(key.to_string());
        key.to_string()
    }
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



    let value = false;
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
        'label2 : loop {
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
        'label2 : loop {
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


