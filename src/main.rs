use rust_course_project_rd::import_report::{ImportReport, aggregate_stats};
use rust_course_project_rd::job::{Job, WorkerId};
use rust_course_project_rd::job_import::parse_tasks;
use rust_course_project_rd::query::by_kind;
use std::collections::VecDeque;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 3 && args[1] == "preview" {
        let path = &args[2..].concat();

        if let Ok(contents) = fs::read_to_string(path) {
            let (tasks, bad_lines) = parse_tasks(&contents);
            let preview: ImportReport = aggregate_stats(&tasks, bad_lines);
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
                    task.kind(),
                    task.priority().get(),
                    task.max_attempts()
                );
            }
        } else {
            eprintln!("Failed to open file");
            print_help();
            std::process::exit(1);
        }
    } else if args.len() == 3 && args[1] == "run" {
        let path = &args[2];
        if let Ok(contents) = fs::read_to_string(path) {
            let (rows, _) = parse_tasks(&contents);
            let jobs = rows.into_iter().map(Job::new).collect();
            let executed = run_all(jobs);
            for job in executed {
                println!("{}", job);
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

fn run_all(mut queue: VecDeque<Job>) -> Vec<Job> {
    let worker = WorkerId::generate();
    let mut done = Vec::new();
    while let Some(mut job) = queue.pop_front() {
        job.start(worker).expect("job from queue can start");
        match execute(job.kind(), job.attempts()) {
            Ok(()) => job.succeed().expect("running job can succeed"),
            Err(error) => job.fail(&error).expect("running job can fail"),
        }
        if job.status().is_finished() {
            done.push(job);
        } else {
            queue.push_back(job);
        }
    }
    done
}

fn execute(kind: &str, attempt: u8) -> Result<(), String> {
    match (kind, attempt) {
        ("image_resize", 1) => Err("timeout".to_string()),
        ("report_generation", _) => Err("template not found".to_string()),
        _ => Ok(()),
    }
}

fn print_help() {
    eprintln!("Supported commands:");
    eprintln!("job-queue preview path/to/file   Preview tasks import from file");
    eprintln!("find path/to/file <kind>         Find tasks with specified kind")
}
