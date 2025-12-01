use std::{env, fs};
use std::path::Path;

fn main() {
    let path = Path::new("/home/jonasb/.zshrc");
    
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        println!("Usage:\n  jal -r [alias]\n  jal -a [alias] [command]");
        return;
    }
    
    match args[1].as_str() {
        "-r" => {
            if args.len() < 3 {
                eprintln!("Usage: jal -r [alias]");
                return;
            }
            remove_alias(args[2].as_str(), path)
        },
        "-a" => {
            if args.len() < 4 {
                eprintln!("Usage: jal -a [alias] [command]");
                return;
            }
            add_alias(args[2].as_str(), args[3].as_str(), path)
        },
        _ => {}
    };
}

fn remove_alias(alias: &str, path: &Path) {
    let contents = fs::read_to_string(path).unwrap();
    let mut new_contents = String::new();
    for line in contents.lines() {
        if !(line.contains(alias) && line.contains("alias")) {
            new_contents.push_str((line.to_string() + "\n").as_str());
        }
    }
    fs::write(path, new_contents).unwrap();
}

fn add_alias(alias: &str, command: &str, path: &Path) {
    let mut contents = fs::read_to_string(path).unwrap();
    contents.push_str(format!("alias {}=\"{}\"\n", alias, command).as_str());
    fs::write(path, contents).unwrap();
}