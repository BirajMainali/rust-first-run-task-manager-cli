use crate::models::{Task, TaskPriority};

pub struct TaskManager {
    tasks: Vec<Task>,
}

impl TaskManager {
    pub fn new() -> Self {
        TaskManager { tasks: Vec::new() }
    }

    pub fn add_task(&mut self, title: String, priority: TaskPriority) -> Result<&str, &str> {
        let next_id = (self.tasks.len() as i32) + 1;

        if title.is_empty() {
            return Err("Task title is required.");
        }

        let new_task = Task {
            id: next_id,
            title: title,
            priority,
        };

        self.tasks.push(new_task);
        return Ok("Task successfully created, Thanks!");
    }

    // pub fn search(&self, search_term: Option<&String>) {
    //     self.tasks
    //         .iter()
    //         .filter(|task| match search_term {
    //             None => true,
    //             Some(term) => {
    //                 let needle = term.trim().to_lowercase();
    //                 task.title.to_lowercase().contains(&needle)
    //             }
    //         })
    //         .for_each(|task| {
    //             println!(
    //                 "TaskId : {} Task Name : {} Priority: {}",
    //                 task.id, task.title, task.priority
    //             )
    //         });
    // }

    pub fn search(&self, search_term: Option<&String>) {
        self.tasks
            .iter()
            .filter(|task| {
                search_term.map_or(true, |term| {
                    task.title
                        .to_lowercase()
                        .contains(&term.trim().to_lowercase())
                })
            })
            .for_each(|task| {
                println!(
                    "TaskId : {} Task Name : {} Priority: {}",
                    task.id, task.title, task.priority
                )
            });
    }

    pub fn remove_task(&mut self, task_id: i32) -> Result<String, String> {
        let task_index = self.tasks.iter().position(|x| x.id == task_id);
        match task_index {
            Some(index) => {
                self.tasks.remove(index);
                Ok(format!("Task removed with Task Id:  {} ", task_id))
            }
            None => Err(format!("Task with Id {} not found.", task_id)),
        }
    }
}
