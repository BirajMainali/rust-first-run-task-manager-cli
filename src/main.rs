use std::io;

use crate::{manager::TaskManager, models::TaskPriority};

mod manager;
mod models;

fn main() {
    let mut manager = TaskManager::new();
    loop {
        match prompt_choice() {
            UserAction::AddTask => {
                let title = prompt_task_title_input();
                let priority = prompt_task_priority_input();
                let result = manager.add_task(title, priority);
                match result {
                    Ok(msg) => println!("{}", msg),
                    Err(err) => println!("{}", err),
                }
            }
            UserAction::SearchTask => {
                let title = prompt_task_title_input();
                match title.is_empty() {
                    true => manager.search(None),
                    false => manager.search(Some(&title)),
                }
            }
            UserAction::DeleteTask => {
                let task_id = prompt_task_id();
                let result = manager.remove_task(task_id);
                match result {
                    Err(error) => println!("{}", error),
                    Ok(msg) => println!("{}", msg),
                }
            }
            UserAction::ListTask => {
                manager.search(None); // Reuse search with None to list all
            }
            UserAction::Exit => {
                println!("Goodbye!");
                break;
            }
        }
    }
}

fn prompt_task_title_input() -> String {
    loop {
        println!("Enter task title:");
        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        return input;
    }
}

fn prompt_task_priority_input() -> TaskPriority {
    loop {
        println!("Select Priority: (1: High, 2: Medium, 3: Low)");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match input.trim() {
            "1" => return TaskPriority::High,
            "2" => return TaskPriority::Medium,
            "3" => return TaskPriority::Low,
            _ => println!("Invalid selection, please try again."),
        }
    }
}
fn prompt_task_id() -> i32 {
    loop {
        println!("Enter Task Id:");
        let mut input = String::new();

        std::io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match input.trim().parse::<i32>() {
            Ok(id) => return id,
            Err(_) => println!("Invalid Id. Please enter a valid number."),
        }
    }
}

fn prompt_choice() -> UserAction {
    loop {
        println!("\n--- Task Manager ---");
        println!("1. Add Task");
        println!("2. Search Task");
        println!("3. Delete Task");
        println!("4. List All Tasks");
        println!("5. Exit");
        print!("Choose an option (1-5): ");

        // Ensure the prompt prints before input
        use std::io::{self, Write};
        io::stdout().flush().unwrap();

        let mut option = String::new();
        io::stdin()
            .read_line(&mut option)
            .expect("Failed to read line");

        match option.trim() {
            "1" => return UserAction::AddTask,
            "2" => return UserAction::SearchTask,
            "3" => return UserAction::DeleteTask,
            "4" => return UserAction::ListTask,
            "5" => return UserAction::Exit,
            _ => println!("Invalid selection. Please enter a number between 1 and 5."),
        }
    }
}

enum UserAction {
    AddTask,
    SearchTask,
    DeleteTask,
    ListTask,
    Exit,
}
