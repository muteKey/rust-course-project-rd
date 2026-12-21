use crate::job_import::{JobRow, Priority};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct JobId(Uuid);

use std::fmt;

impl JobId {
    /// Generates a random version 4 UUID for a new job.
    pub fn generate() -> JobId {
        JobId(Uuid::new_v4())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorkerId(Uuid);

impl WorkerId {
    pub fn generate() -> WorkerId {
        WorkerId(Uuid::new_v4())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum JobStatus {
    Pending,
    Running { worker: WorkerId },
    Succeeded,
    Failed { error: String },
    DeadLettered { error: String },
    Cancelled,
}

impl JobStatus {
    pub fn name(&self) -> &'static str {
        match self {
            JobStatus::Pending => "pending",
            JobStatus::Running { .. } => "running",
            JobStatus::Succeeded => "succeeded",
            JobStatus::Failed { .. } => "failed",
            JobStatus::DeadLettered { .. } => "dead_lettered",
            JobStatus::Cancelled => "cancelled",
        }
    }

    pub fn is_finished(&self) -> bool {
        matches!(
            self,
            JobStatus::Succeeded | JobStatus::DeadLettered { .. } | JobStatus::Cancelled
        )
    }
}

#[derive(Debug)]
pub struct Job {
    id: JobId,
    kind: String,
    priority: Priority,
    max_attempts: u8,
    attempts: u8,
    status: JobStatus,
    history: Vec<JobEvent>,
}

impl Job {
    pub fn new(new: JobRow) -> Self {
        Job {
            id: JobId::generate(),
            kind: new.kind().to_string(),
            priority: new.priority(),
            max_attempts: new.max_attempts(),
            attempts: 0,
            status: JobStatus::Pending,
            history: vec![JobEvent::Created],
        }
    }

    pub fn id(&self) -> JobId {
        self.id
    }

    /// Borrows the kind used to select an executor.
    pub fn kind(&self) -> &str {
        &self.kind
    }

    pub fn priority(&self) -> Priority {
        self.priority
    }

    pub fn attempts(&self) -> u8 {
        self.attempts
    }

    pub fn status(&self) -> &JobStatus {
        &self.status
    }

    pub fn history(&self) -> &[JobEvent] {
        &self.history
    }

    pub fn start(&mut self, worker: WorkerId) -> Result<(), TransitionError> {
        match self.status {
            JobStatus::Pending | JobStatus::Failed { .. } => {
                self.attempts += 1;
                self.status = JobStatus::Running { worker };
                self.history.push(JobEvent::Started {
                    worker,
                    attempt: self.attempts,
                });
                Ok(())
            }
            _ => Err(TransitionError {
                action: "start",
                from: self.status.name(),
            }),
        }
    }

    pub fn succeed(&mut self) -> Result<(), TransitionError> {
        match self.status {
            JobStatus::Running { .. } => {
                self.status = JobStatus::Succeeded;
                self.history.push(JobEvent::Succeeded);
                Ok(())
            }
            _ => Err(TransitionError {
                action: "succeed",
                from: self.status.name(),
            }),
        }
    }

    pub fn fail(&mut self, error: &str) -> Result<(), TransitionError> {
        let JobStatus::Running { .. } = self.status else {
            return Err(TransitionError {
                action: "fail",
                from: self.status.name(),
            });
        };
        let error = error.to_string();
        if self.attempts < self.max_attempts {
            self.history.push(JobEvent::Failed {
                attempt: self.attempts,
                error: error.clone(),
            });
            self.status = JobStatus::Failed { error };
        } else {
            self.history.push(JobEvent::DeadLettered {
                error: error.clone(),
            });
            self.status = JobStatus::DeadLettered { error };
        }
        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), TransitionError> {
        match self.status {
            JobStatus::Pending | JobStatus::Failed { .. } => {
                self.status = JobStatus::Cancelled;
                self.history.push(JobEvent::Cancelled);
                Ok(())
            }
            _ => Err(TransitionError {
                action: "cancel",
                from: self.status.name(),
            }),
        }
    }
}

impl fmt::Display for Job {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:<20} {:<14} attempts {}  events {}",
            self.kind(),
            self.status().name(),
            self.attempts(),
            self.history().len()
        )?;
        if let JobStatus::DeadLettered { error } = self.status() {
            write!(f, "  ({error})")?;
        }

        Ok(())
    }
}

#[derive(Debug, PartialEq)]
pub struct TransitionError {
    pub action: &'static str,
    pub from: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub enum JobEvent {
    Created,
    Started { worker: WorkerId, attempt: u8 },
    Succeeded,
    Failed { attempt: u8, error: String },
    DeadLettered { error: String },
    Cancelled,
}
#[cfg(test)]
mod tests {
    use super::*;

    enum AllowedTransitionChain {
        PendingToRunning,
        PendingToCancelled,
        RunningToSucceed,
        RunningToFailed,
        RunningToDeadLettered,
    }

    fn new_job(max_attempts: u8) -> Job {
        Job::new(JobRow::try_new("send_email".to_string(), 2, max_attempts).unwrap())
    }

    fn job_using(transition_chain: AllowedTransitionChain, max_attempts: u8) -> Job {
        match transition_chain {
            AllowedTransitionChain::PendingToRunning => {
                let mut job = new_job(max_attempts);
                let worker = WorkerId::generate();
                job.start(worker).unwrap();
                job
            }
            AllowedTransitionChain::PendingToCancelled => {
                let mut job = new_job(max_attempts);
                job.cancel().unwrap();
                job
            }
            AllowedTransitionChain::RunningToSucceed => {
                let mut job = new_job(max_attempts);
                let worker = WorkerId::generate();
                job.start(worker).unwrap();
                job.succeed().unwrap();
                job
            }
            AllowedTransitionChain::RunningToFailed => {
                let mut job = new_job(max_attempts);
                let worker = WorkerId::generate();
                job.start(worker).unwrap();
                job.fail("timeout").unwrap();
                job
            }
            AllowedTransitionChain::RunningToDeadLettered => {
                let mut job = new_job(1);
                let worker = WorkerId::generate();
                job.start(worker).unwrap();
                job.fail("timeout").unwrap();
                job
            }
        }
    }

    #[test]
    fn test_new_job() {
        let job = new_job(2);
        assert!(job.attempts == 0);
        assert!(job.history.len() == 1);
        assert!(job.status == JobStatus::Pending);
        assert!(job.history.contains(&JobEvent::Created))
    }

    #[test]
    fn test_forbidden_transitions_from_pending() {
        let mut job = new_job(2);

        let error = job.succeed().unwrap_err();
        assert!(error.action == "succeed");

        let mut job = new_job(2);
        let error = job.fail("timeout").unwrap_err();
        assert!(error.action == "fail");
    }

    #[test]
    fn test_forbidden_transitions_from_running() {
        let mut job = job_using(AllowedTransitionChain::PendingToRunning, 3);
        let worker = WorkerId::generate();
        let error = job.start(worker).unwrap_err();
        assert!(error.action == "start");

        let error = job.cancel().unwrap_err();
        assert!(error.action == "cancel");
    }

    #[test]
    fn test_forbidden_transitions_from_failed() {
        let mut job = job_using(AllowedTransitionChain::RunningToFailed, 3);
        let error = job.succeed().unwrap_err();
        assert!(error.action == "succeed");

        let error = job.fail("timeout").unwrap_err();
        assert!(error.action == "fail");
    }

    #[test]
    fn test_forbidden_transitions_from_final_transitions() {
        let final_transitions = vec![
            AllowedTransitionChain::RunningToDeadLettered,
            AllowedTransitionChain::RunningToSucceed,
            AllowedTransitionChain::PendingToCancelled,
        ];

        for transition in final_transitions {
            let mut job = job_using(transition, 3);
            let error = job.succeed().unwrap_err();
            assert!(error.action == "succeed");

            let error = job.fail("timeout").unwrap_err();
            assert!(error.action == "fail");

            let worker = WorkerId::generate();
            let error = job.start(worker).unwrap_err();
            assert!(error.action == "start");

            let error = job.cancel().unwrap_err();
            assert!(error.action == "cancel");
        }
    }

    #[test]
    fn test_allowed_transitions_from_pending() {
        let mut job = new_job(3);
        let worker = WorkerId::generate();
        let result = job.start(worker);
        assert!(result.is_ok());
        assert!(job.attempts == 1);
        assert!(job.history().len() == 2);
        assert!(job.status().name() == "running");

        let mut job = new_job(3);
        let result = job.cancel();
        assert!(result.is_ok());
        assert!(job.attempts == 0);
        assert!(job.history().len() == 2);
        assert!(job.status().name() == "cancelled");
    }

    #[test]
    fn test_allowed_transitions_from_running() {
        let mut job = job_using(AllowedTransitionChain::PendingToRunning, 1);
        let result = job.succeed();
        assert!(result.is_ok());
        assert!(job.attempts == 1);
        assert!(job.history().len() == 3);
        assert!(job.history().contains(&JobEvent::Created));
        assert!(job.history().contains(&JobEvent::Succeeded));
        assert!(job.status().name() == "succeeded");

        let mut job = job_using(AllowedTransitionChain::PendingToRunning, 1);
        let error_text = String::from("timeout");
        let result = job.fail(&error_text);
        assert!(result.is_ok());
        assert!(job.history().len() == 3);
        assert!(
            job.history()
                .contains(&JobEvent::DeadLettered { error: error_text })
        );
        assert!(job.status().name() == "dead_lettered");

        let mut job = job_using(AllowedTransitionChain::PendingToRunning, 4);
        let error_text = String::from("timeout");
        let result = job.fail(&error_text);
        assert!(result.is_ok());
        assert!(job.history().len() == 3);
        assert!(job.history().contains(&JobEvent::Failed {
            attempt: 1,
            error: error_text
        }));
    }

    #[test]
    fn test_allowed_transitions_from_failed() {
        let mut job = job_using(AllowedTransitionChain::RunningToFailed, 3);
        let worker = WorkerId::generate();
        let result = job.start(worker);
        assert!(result.is_ok());
        assert!(job.status == JobStatus::Running { worker });
        assert!(job.attempts == 2);

        let mut job = job_using(AllowedTransitionChain::RunningToFailed, 3);
        let result = job.cancel();
        assert!(result.is_ok());
        assert!(job.status == JobStatus::Cancelled);
    }
}
