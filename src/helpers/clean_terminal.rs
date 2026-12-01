use std::process::Command;

pub fn clean(){
    Command::new("cmd").args(["/c", "cls"]).status().unwrap();
}