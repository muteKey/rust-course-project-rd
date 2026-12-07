use rust_course_project_rd::PreviewStats;
use rust_course_project_rd::aggregate_stats;
use rust_course_project_rd::parse_tasks;
use rust_course_project_rd::query::by_kind;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 3 && args[1] == "preview" {
        let path = &args[2..].concat();

        if let Ok(contents) = fs::read_to_string(path) {
            let (tasks, bad_lines) = parse_tasks(&contents);
            let preview: PreviewStats = aggregate_stats(&tasks, bad_lines);
            println!("{}", preview);
        } else {
            eprintln!("Failed to open file");
            print_help();
            std::process::exit(1);
        }
    } else if args.len() == 4 && args[1] == "find" {
        let path = &args[2];
        if let Ok(contents) = fs::read_to_string(path) {
            let kind = &args[3];
            let (tasks, _) = parse_tasks(&contents);
            let tasks = by_kind(&tasks, kind);
            for (i, task) in tasks.iter().enumerate() {
                println!(
                    "{}: {} {} {}",
                    i + 1,
                    task.kind,
                    task.priority,
                    task.max_attempts
                );
            }
        } else {
            eprintln!("Failed to open file");
            print_help();
            std::process::exit(1);
        }
    } else {
        print_help();
        std::process::exit(1);
    }
}

fn print_help() {
    eprintln!("Supported commands:");
    eprintln!("job-queue preview path/to/file   Preview tasks import from file");
    eprintln!("find path/to/file <kind>         Find tasks with specified kind")
}
