use crate::job_import::JobRow;
use crate::job_import::ParseLineError;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::fmt;
pub struct ImportReport {
    pub total_records_count: usize,
    pub bad_lines: Vec<ParseLineError>,
    pub correct_tasks_count: usize,
    pub count_by_kind: HashMap<String, u32>,
}

impl fmt::Display for ImportReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for bad_line in &self.bad_lines {
            writeln!(f, "{}", bad_line)?;
        }
        writeln!(f, "Total tasks count: {}", self.total_records_count)?;
        writeln!(f, "Correct tasks count: {}", self.correct_tasks_count)?;
        writeln!(f, "Invalid tasks count: {}", self.bad_lines.len())?;
        for (kind, score) in &self.count_by_kind {
            writeln!(f, "{}: {}", kind, score)?;
        }
        Ok(())
    }
}

pub fn count_by_kind(tasks: &[JobRow]) -> HashMap<String, u32> {
    let mut counts = BTreeMap::new();
    for task in tasks {
        *counts.entry(task.kind().to_string().clone()).or_insert(0) += 1;
    }
    counts.into_iter().collect()
}

pub fn aggregate_stats(tasks: &[JobRow], bad_lines: Vec<ParseLineError>) -> ImportReport {
    let count_by_kind = count_by_kind(tasks);
    ImportReport {
        total_records_count: tasks.len() + bad_lines.len(),
        bad_lines,
        correct_tasks_count: tasks.len(),
        count_by_kind,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::job_import::parse_tasks;

    #[test]
    fn preview_stats_normal_path() {
        let contents = "email_send,5,3\nreport_generation,8,2";
        let (tasks, bad_lines) = parse_tasks(contents);
        let preview: ImportReport = aggregate_stats(&tasks, bad_lines);
        assert!(preview.bad_lines.is_empty());
        assert!(preview.correct_tasks_count == 2);
    }

    #[test]
    fn preview_stats_has_errors() {
        let contents = ",5,3\nreport_generation,8,2\ndata_export,5,2\nvideo_transcode,10,4,NaN";
        let (tasks, bad_lines) = parse_tasks(contents);
        let preview: ImportReport = aggregate_stats(&tasks, bad_lines);
        assert!(preview.bad_lines.len() == 2);

        let contents = "notification_push,9,5\nreport_generation,2026,2\ndata_export,5,2025\ncleanup_expired,,1";
        let (tasks, bad_lines) = parse_tasks(contents);
        let preview: ImportReport = aggregate_stats(&tasks, bad_lines);
        assert!(preview.bad_lines.len() == 3);
    }

    #[test]
    fn tasks_use_after_aggregate() {
        let contents = ",5,3\nreport_generation,8,2\ndata_export,5,2\nvideo_transcode,10,4,NaN";
        let (tasks, bad_lines) = parse_tasks(contents);
        _ = aggregate_stats(&tasks, bad_lines);
        assert!(tasks.len() == 2);
    }
}
