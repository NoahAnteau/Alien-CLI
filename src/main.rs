use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

const VERSION: &str = "1.0.0";

fn home() -> String {
    env::var("HOME").expect("Could not find HOME directory")
}

fn aliases_path() -> String {
    format!("{}/.alien_aliases.sh", home())
}

fn zshrc_path() -> String {
    format!("{}/.zshrc", home())
}

fn ensure_alias_file() {
    let path = aliases_path();
    if !Path::new(&path).exists() {
        fs::File::create(&path).expect("Could not create alias file");
    }
}

fn alias_exists(name: &str) -> bool {
    let contents = fs::read_to_string(aliases_path()).unwrap_or_default();
    contents.contains(&format!("#ALIAS|{}|", name))
}

fn init() {
    ensure_alias_file();

    let source_line = "source ~/.alien_aliases.sh";
    let zshrc = zshrc_path();

    let contents = fs::read_to_string(&zshrc).unwrap_or_default();

    if !contents.contains(source_line) {
        let mut file = OpenOptions::new()
            .append(true)
            .create(true)
            .open(&zshrc)
            .unwrap();

        writeln!(file, "\n# Added by Alien CLI\n{}", source_line).unwrap();
        println!("Alien initialized. Run: exec zsh");
    } else {
        println!("Alien already initialized.");
    }
}

fn create(name: &str, command: &str) {
    ensure_alias_file();

    if alias_exists(name) {
        println!("Alias '{}' already exists. Use alien edit.", name);
        return;
    }

    let mut file = OpenOptions::new()
        .append(true)
        .open(aliases_path())
        .unwrap();

    writeln!(file, "#ALIAS|{}|{}", name, command).unwrap();
    writeln!(file, "{}() {{ {}; }}", name, command).unwrap();

    println!("Created alias '{}'. Run: exec zsh", name);
}

fn view() {
    let contents = fs::read_to_string(aliases_path()).unwrap_or_default();

    println!("Aliases:");
    for line in contents.lines() {
        if line.starts_with("#ALIAS|") {
            let parts: Vec<&str> = line.split('|').collect();
            println!("  {} -> {}", parts[1], parts[2]);
        }
    }
}

fn delete(name: &str) {
    let contents = fs::read_to_string(aliases_path()).unwrap_or_default();
    let mut new_contents = String::new();
    let mut skip_next = false;

    for line in contents.lines() {
        if line.starts_with(&format!("#ALIAS|{}|", name)) {
            skip_next = true;
            continue;
        }

        if skip_next {
            skip_next = false;
            continue;
        }

        new_contents.push_str(line);
        new_contents.push('\n');
    }

    fs::write(aliases_path(), new_contents).unwrap();
    println!("Deleted alias '{}'. Run: exec zsh", name);
}

fn edit(name: &str, new_command: &str) {
    if !alias_exists(name) {
        println!("Alias '{}' not found.", name);
        return;
    }

    delete(name);
    create(name, new_command);
    println!("Updated alias '{}'.", name);
}

fn rename(old: &str, new: &str) {
    if !alias_exists(old) {
        println!("Alias '{}' not found.", old);
        return;
    }

    if alias_exists(new) {
        println!("Alias '{}' already exists.", new);
        return;
    }

    let contents = fs::read_to_string(aliases_path()).unwrap_or_default();
    let mut new_contents = String::new();

    for line in contents.lines() {
        if line.starts_with(&format!("#ALIAS|{}|", old)) {
            let parts: Vec<&str> = line.split('|').collect();
            new_contents.push_str(&format!("#ALIAS|{}|{}\n", new, parts[2]));
            new_contents.push_str(&format!("{}() {{ {}; }}\n", new, parts[2]));
        } else if line.starts_with(&format!("{}()", old)) {
            continue;
        } else {
            new_contents.push_str(line);
            new_contents.push('\n');
        }
    }

    fs::write(aliases_path(), new_contents).unwrap();
    println!("Renamed '{}' to '{}'. Run: exec zsh", old, new);
}

fn export(file: &str) {
    let contents = fs::read_to_string(aliases_path()).unwrap_or_default();
    fs::write(file, contents).unwrap();
    println!("Exported aliases to {}", file);
}

fn import(file: &str) {
    let contents = fs::read_to_string(file).expect("Could not read import file");

    let mut alias_file = OpenOptions::new()
        .append(true)
        .open(aliases_path())
        .unwrap();

    writeln!(alias_file, "\n{}", contents).unwrap();
    println!("Imported aliases. Run: exec zsh");
}

fn doctor() {
    println!("Alien Doctor\n");

    if Path::new(&aliases_path()).exists() {
        println!("Alias file exists");
    } else {
        println!("Alias file missing");
    }

    let zshrc = fs::read_to_string(zshrc_path()).unwrap_or_default();
    if zshrc.contains("source ~/.alien_aliases.sh") {
        println!("Shell integration OK");
    } else {
        println!("Run: alien init");
    }

    let path = env::var("PATH").unwrap_or_default();
    if path.contains(".local/bin") {
        println!("~/.local/bin in PATH");
    } else {
        println!("~/.local/bin not in PATH");
    }

    println!("\nDoctor complete.");
}

fn help() {
    println!("\nAlien CLI — Command Alias Manager");
    println!("Version {}\n", VERSION);
    println!("Commands:");
    println!("  init");
    println!("  create <name> \"command\"");
    println!("  edit <name> \"command\"");
    println!("  rename <old> <new>");
    println!("  delete <name>");
    println!("  view");
    println!("  export <file>");
    println!("  import <file>");
    println!("  doctor");
    println!("  --version");
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        help();
        return;
    }

    match args[1].as_str() {
        "init" => init(),
        "create" => {
            if args.len() < 4 {
                println!("Usage: alien create <name> \"command\"");
                return;
            }
            create(&args[2], &args[3]);
        }
        "view" => view(),
        "delete" => {
            if args.len() < 3 {
                println!("Usage: alien delete <name>");
                return;
            }
            delete(&args[2]);
        }
        "edit" => {
            if args.len() < 4 {
                println!("Usage: alien edit <name> \"command\"");
                return;
            }
            edit(&args[2], &args[3]);
        }
        "rename" => {
            if args.len() < 4 {
                println!("Usage: alien rename <old> <new>");
                return;
            }
            rename(&args[2], &args[3]);
        }
        "export" => {
            if args.len() < 3 {
                println!("Usage: alien export <file>");
                return;
            }
            export(&args[2]);
        }
        "import" => {
            if args.len() < 3 {
                println!("Usage: alien import <file>");
                return;
            }
            import(&args[2]);
        }
        "doctor" => doctor(),
        "--version" | "-v" => println!("Alien CLI v{}", VERSION),
        _ => help(),
    }
}