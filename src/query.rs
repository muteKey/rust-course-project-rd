use crate::job_import::JobRow;
use std::ops::RangeInclusive;

#[derive(Default)]
pub struct TaskQuery<'l> {
    pub kind: Option<&'l str>,
    pub priority: Option<RangeInclusive<u8>>,
    pub max_attempts: Option<RangeInclusive<u8>>,
}

impl TaskQuery<'_> {
    pub fn is_empty(&self) -> bool {
        self.kind.is_none() && self.priority.is_none() && self.max_attempts.is_none()
    }
}

pub fn matches(query: &TaskQuery, task: &JobRow) -> bool {
    query.kind.is_none_or(|kind| task.kind() == kind)
        && query
            .priority
            .as_ref()
            .is_none_or(|range| range.contains(&task.priority().get()))
        && query
            .max_attempts
            .as_ref()
            .is_none_or(|range| range.contains(&task.max_attempts()))
}

pub fn top_priority(tasks: &[JobRow]) -> Option<&JobRow> {
    let mut best = tasks.first()?;
    for task in tasks {
        if task.priority().get() > best.priority().get() {
            best = task;
        }
    }
    Some(best)
}

pub fn by_kind<'l>(tasks: &'l [JobRow], kind: &str) -> Vec<&'l JobRow> {
    tasks.iter().filter(|task| task.kind() == kind).collect()
}

pub fn priority_between(tasks: &[JobRow], min: u8, max: u8) -> Vec<&JobRow> {
    tasks
        .iter()
        .filter(|task| (min..=max).contains(&task.priority().get()))
        .collect()
}

pub fn max_attempts_between(tasks: &[JobRow], min: u8, max: u8) -> Vec<&JobRow> {
    tasks
        .iter()
        .filter(|task| (min..=max).contains(&task.max_attempts()))
        .collect()
}

pub fn run<'l>(query: &TaskQuery, tasks: &'l [JobRow]) -> Vec<&'l JobRow> {
    if query.is_empty() {
        return tasks.iter().collect();
    }
    tasks.iter().filter(|task| matches(query, task)).collect()
}

#[cfg(test)]
mod tests {
    use crate::job_import::parse_tasks;

    use super::*;

    fn tasks() -> Vec<JobRow> {
        let text = std::fs::read_to_string("jobs_import_practice.csv").expect("cannot read file");
        let (tasks, _) = parse_tasks(&text);
        tasks
    }

    #[test]
    fn check_only_kind_filter() {
        let tasks = tasks();
        let result = {
            let filter = TaskQuery {
                kind: Some("email_send"),
                ..TaskQuery::default()
            };
            run(&filter, &tasks)
        };
        assert!(result.len() == 9);
        assert!(std::ptr::eq(result[0], &tasks[0]));
    }

    #[test]
    fn check_only_priority_filter() {
        let tasks = tasks();
        let result = {
            let filter = TaskQuery {
                priority: Some(8..=10),
                ..TaskQuery::default()
            };

            run(&filter, &tasks)
        };
        assert!(result.len() == 30);
    }

    #[test]
    fn check_only_attempts_filter() {
        let tasks = tasks();
        let result = {
            let filter = TaskQuery {
                max_attempts: Some(4..=7),
                ..TaskQuery::default()
            };
            run(&filter, &tasks)
        };
        assert!(result.len() == 32);
    }

    #[test]
    fn check_filter_combinations() {
        let tasks = tasks();
        let filter = TaskQuery {
            kind: Some("image_resize"),
            max_attempts: Some(4..=7),
            priority: None,
        };
        let result = run(&filter, &tasks);
        assert!(result.len() == 3);

        let filter = TaskQuery {
            kind: None,
            max_attempts: Some(3..=7),
            priority: Some(4..=7),
        };
        let result = run(&filter, &tasks);
        assert!(result.len() == 24);

        let filter = TaskQuery {
            kind: Some("data_export"),
            max_attempts: Some(1..=10),
            priority: Some(1..=8),
        };
        let result = run(&filter, &tasks);
        assert!(result.len() == 7);

        let filter = TaskQuery {
            kind: Some("email_send"),
            max_attempts: None,
            priority: Some(1..=12),
        };

        let result = run(&filter, &tasks);
        assert!(result.len() == 9);
    }

    #[test]
    fn check_query_result_order() {
        let filter = TaskQuery {
            kind: Some("email_send"),
            priority: Some(5..=10),
            max_attempts: Some(3..=3),
        };
        let tasks = tasks();
        let result = run(&filter, &tasks);
        assert!(result.len() == 3);
        assert!(result[0].priority().get() == 5);
        assert!(result[1].priority().get() == 9);
        assert!(result[2].priority().get() == 6);
    }

    #[test]
    fn check_top_priority() {
        let tasks = tasks();
        let result = top_priority(&tasks).unwrap();
        assert!(result.kind() == "webhook_delivery");
        assert!(result.priority().get() == 10);
        assert!(result.max_attempts() == 5);
    }
}
