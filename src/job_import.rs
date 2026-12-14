use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Priority(u8);

impl Priority {
    pub fn try_new(value: u8) -> Result<Priority, ValidationError> {
        if value <= 10 {
            Ok(Priority(value))
        } else {
            Err(ValidationError::PriorityOutOfRange(value))
        }
    }

    pub fn get(self) -> u8 {
        self.0
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct JobRow {
    kind: String,       // "send_email"
    priority: Priority, // 5
    max_attempts: u8,   // 3
}

impl JobRow {
    pub fn kind(&self) -> &str {
        &self.kind
    }

    pub fn priority(&self) -> Priority {
        self.priority
    }

    pub fn max_attempts(&self) -> u8 {
        self.max_attempts
    }
}

impl JobRow {
    pub fn try_new(
        kind: String,
        priority: u8,
        max_attempts: u8,
    ) -> Result<JobRow, ValidationError> {
        if kind.is_empty() {
            return Err(ValidationError::EmptyKind);
        }

        let priority = Priority::try_new(priority)?;
        if max_attempts == 0 {
            return Err(ValidationError::AttemptsOutOfRange(max_attempts));
        }
        Ok(JobRow {
            kind: kind.to_string(),
            priority,
            max_attempts,
        })
    }
}

pub struct ParseLineError {
    pub line: usize,
    pub error: ValidationError,
}

impl fmt::Display for ParseLineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Line {}: {}", self.line + 1, self.error)?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    IncorrectFieldsNumber,
    IncorrectPriorityValue,
    IncorrectMaxAttemptsValue,
    EmptyKind,
    PriorityOutOfRange(u8),
    AttemptsOutOfRange(u8),
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidationError::EmptyKind => write!(f, "kind must not be empty"),
            ValidationError::PriorityOutOfRange(value) => {
                write!(f, "priority {value} is out of range 0..=10")
            }
            ValidationError::AttemptsOutOfRange(value) => {
                write!(f, "max_attempts {value} is out of range 1..=255")
            }
            ValidationError::IncorrectFieldsNumber => write!(f, "Incorrect fields number"),
            ValidationError::IncorrectMaxAttemptsValue => write!(f, "Invalid max attempts value"),
            ValidationError::IncorrectPriorityValue => write!(f, "Invalid priority value"),
        }
    }
}

pub fn parse_line(line: &str) -> Result<JobRow, ValidationError> {
    let fields: Vec<&str> = line.split(',').collect();
    if fields.len() != 3 {
        return Err(ValidationError::IncorrectFieldsNumber);
    }

    let kind = fields[0].trim().to_string();

    if kind.is_empty() {
        return Err(ValidationError::EmptyKind);
    }

    let priority_result: Option<u8> = fields[1].trim().parse().ok();
    let max_attempts_result: Option<u8> = fields[2].trim().parse().ok();

    match (priority_result, max_attempts_result) {
        (Some(priority), Some(max_attempts)) => JobRow::try_new(kind, priority, max_attempts),
        (None, _) => Err(ValidationError::IncorrectPriorityValue),
        (_, None) => Err(ValidationError::IncorrectMaxAttemptsValue),
    }
}

pub fn parse_tasks(text: &str) -> (Vec<JobRow>, Vec<ParseLineError>) {
    let mut tasks = Vec::new();
    let mut bad_lines = Vec::new();

    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }

        match parse_line(line) {
            Ok(task) => tasks.push(task),
            Err(error) => bad_lines.push(ParseLineError { line: index, error }),
        }
    }
    (tasks, bad_lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_line_empty_kind() {
        let result: Result<JobRow, ValidationError> = parse_line(",2,1");
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err, ValidationError::EmptyKind);
    }

    #[test]
    fn parse_line_incorrect_priority() {
        let result = parse_line("archive_backup,high,1");
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err, ValidationError::IncorrectPriorityValue);
    }

    #[test]
    fn parse_line_priority_overflow() {
        let result = parse_line("archive_backup,256,1");
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err, ValidationError::IncorrectPriorityValue);
    }
    #[test]
    fn parse_line_max_attempts_overflow() {
        let result = parse_line("archive_backup,7,256");
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err, ValidationError::IncorrectMaxAttemptsValue);
    }

    #[test]
    fn parse_line_max_attempts_incorrect_value() {
        let result = parse_line("archive_backup,7,2y");
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err, ValidationError::IncorrectMaxAttemptsValue);
    }

    #[test]
    fn parse_line_too_many_items() {
        let result = parse_line("archive_backup,7,256,undefined");
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err, ValidationError::IncorrectFieldsNumber);
    }

    #[test]
    fn parse_line_happy_path() {
        let result = parse_line("archive_backup,7,2");
        assert!(result.is_ok());
        let task = result.unwrap();
        assert_eq!(task.kind, "archive_backup");
        assert_eq!(task.priority, Priority::try_new(7).unwrap());
        assert_eq!(task.max_attempts, 2);
    }
    #[test]
    fn parse_line_trim() {
        let result = parse_line("  send_email, 0,4 ");
        assert!(result.is_ok());
        let task = result.unwrap();
        assert_eq!(task.kind, "send_email");
        assert_eq!(task.priority, Priority::try_new(0).unwrap());
        assert_eq!(task.max_attempts, 4);
    }
}
