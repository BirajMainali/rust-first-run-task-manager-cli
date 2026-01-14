use core::fmt;

#[derive(Debug)]
pub struct Task {
    pub id: i32,
    pub title: String,
    pub priority: TaskPriority,
}

#[derive(Debug, PartialEq, PartialOrd)]
pub enum TaskPriority {
    High = 1,
    Medium = 2,
    Low = 3,
}

impl fmt::Display for TaskPriority {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let label = match self {
            TaskPriority::High => "🔥 High",
            TaskPriority::Medium => "⚡ Medium",
            TaskPriority::Low => "💤 Low",
        };
        write!(f, "{}", label)
    }
}
