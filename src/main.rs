use std::env;
use std::fs::{self,OpenOptions};
use std::io::Write;

const FILE_PATH: &str = "task.txt";

fn add_task(task: &str) {
    let content = fs::read_to_string(FILE_PATH).unwrap_or_default();
    let task_num = content.lines().count()+1;

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(FILE_PATH)
        .expect("Could not open or create tasks.");

    writeln!(file,"{}. {}", task_num,task).expect("Could not write into tasks");
    println!("Added: {}. {}",task_num,task);
}

fn list_tasks(){
    let content = fs::read_to_string(FILE_PATH).unwrap_or_default();

    if content.trim().is_empty() {
        println!("No tasks found");
        return;
    }

    for line in content.lines(){
        println!("{}", line)
    }
}

fn remove_task(num: usize){
    let content = fs::read_to_string(FILE_PATH).unwrap_or_default();
    let mut lines: Vec<&str> = content.lines().collect();

    if num == 0 || num > lines.len(){
        println!("Invalid task number...");
        return;
    }

    let removed = lines.remove(num-1);
    println!("removed: {}", removed);

    let mut updated_tasks: Vec<String> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let task_text = match line.split_once(". ") {
            Some((_old_num,text)) => text,
            None => line,
        };
        updated_tasks.push(format!("{}. {}",index+1,task_text))
    }

    let new_content = if updated_tasks.is_empty() {
        String::new()
    }
    else{
        format!("{}\n",updated_tasks.join("\n"))
    };

    fs::write(FILE_PATH,new_content).expect("Could not rearrange.");
    return;
}

fn main(){
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Usage: todo <add/list/remove> [task]");
        return;
    }

    let command = &args[1];

    if command == "add" {
        if args.len() < 3 {
            println!("Please provide and action");
            return;
        }
        let task = &args[2];
        add_task(task);
    }
    else if command == "list" {
        if args.len() > 2 {
            println!("Did u mean: todo list");
            return;
        }
        list_tasks();
    }
    else if command == "remove" {
        if args.len() == 3 {
            match args[2].parse::<usize>(){
                Ok(num) => remove_task(num),
                Err(_) => {
                    println!("Please provide a valid task number");
                    return;
                }
            }
        }
        else{
            println!("did you mean: todo remove <task number>");
            return;
        }
    }
    else if command == "--version" || command == "-v" {
        println!("todo v{}", env!("CARGO_PKG_VERSION"));
        return;
    }
    else {
        println!("Unknown command: {}",command);
    }
}