use std::collections::HashMap;
use std::process::Command;
use crate::structs::config::Config;

pub fn test() -> Config{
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
