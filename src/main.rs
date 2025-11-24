use std::env;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;

/// Name of the file where tasks are stored.
const TODO_FILE_NAME: &str = ".stack_todo";

fn main() {
    let mut args = env::args().skip(1); // skip program name

    match args.next().as_deref() {
        Some("push") => {
            let task = args.collect::<Vec<_>>().join(" ");
            if task.trim().is_empty() {
                eprintln!("Usage: todo push <task description>");
                std::process::exit(1);
            }
            if let Err(e) = cmd_push(&task) {
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        }
        Some("pop") => {
            if let Err(e) = cmd_pop() {
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        }
        Some("list") => {
            let mode = args.next();
            let show_all = matches!(mode.as_deref(), Some("all"));
            if let Err(e) = cmd_list(show_all) {
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        }
        _ => {
            print_usage();
            std::process::exit(1);
        }
    }
}

fn print_usage() {
    eprintln!("Usage:");
    eprintln!("  todo list          # show top 5 tasks (stack top first)");
    eprintln!("  todo list all      # show all tasks");
    eprintln!("  todo push <task>   # push a new task on top of the stack");
    eprintln!("  todo pop           # pop the top task and show remaining top 5");
}

/// Path to the todo file, usually ~/.stack_todo
fn todo_file_path() -> PathBuf {
    if let Ok(home) = env::var("HOME") {
        PathBuf::from(home).join(TODO_FILE_NAME)
    } else {
        // Fallback: current directory
        PathBuf::from(TODO_FILE_NAME)
    }
}

/// Load tasks from the file; each line is one task.
/// The last line is the top of the stack.
fn load_tasks() -> io::Result<Vec<String>> {
    let path = todo_file_path();
    if !path.exists() {
        return Ok(Vec::new());
    }

    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut tasks = Vec::new();

    for line in reader.lines() {
        let line = line?;
        if !line.trim().is_empty() {
            tasks.push(line);
        }
    }

    Ok(tasks)
}

/// Save tasks to the file, one per line.
fn save_tasks(tasks: &[String]) -> io::Result<()> {
    let path = todo_file_path();
    if let Some(parent) = path.parent() {
        if !parent.exists() {
            fs::create_dir_all(parent)?;
        }
    }

    let mut file = File::create(path)?;
    for task in tasks {
        writeln!(file, "{task}")?;
    }
    Ok(())
}

/// Push a new task onto the stack.
fn cmd_push(task: &str) -> io::Result<()> {
    let mut tasks = load_tasks()?;
    tasks.push(task.to_string());
    save_tasks(&tasks)?;
    println!("Pushed: {}", task);
    Ok(())
}

/// Pop the top task and show remaining top 5.
fn cmd_pop() -> io::Result<()> {
    let mut tasks = load_tasks()?;

    match tasks.pop() {
        Some(done) => {
            save_tasks(&tasks)?;
            println!("Done: {}", done);
            println!();
            println!("Remaining (top 5):");
            print_top_n(&tasks, 5);
            Ok(())
        }
        None => {
            println!("No tasks to pop.");
            Ok(())
        }
    }
}

/// List tasks: either all or top 5.
fn cmd_list(all: bool) -> io::Result<()> {
    let tasks = load_tasks()?;

    if tasks.is_empty() {
        println!("No tasks in the stack.");
        return Ok(());
    }

    if all {
        println!("All tasks (top first):");
        print_top_n(&tasks, tasks.len());
    } else {
        println!("Top 5 tasks:");
        print_top_n(&tasks, 5);
    }

    Ok(())
}

/// Print at most `n` tasks, starting from the top of the stack.
/// Top = last element in the vector.
fn print_top_n(tasks: &[String], n: usize) {
    let len = tasks.len();
    let count = n.min(len);

    if count == 0 {
        println!("(none)");
        return;
    }

    // Iterate from top (last) backwards
    for (idx_from_top, task) in tasks.iter().rev().take(count).enumerate() {
        // 1 = top of stack
        let number = idx_from_top + 1;
        println!("{number}. {task}");
    }

    if len > count {
        println!("...and {} more below.", len - count);
    }
}
