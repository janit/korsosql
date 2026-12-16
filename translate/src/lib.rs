mod lexer;
mod spede;
mod translator;
#[cfg(target_arch = "wasm32")]
mod wasm;

use serde::Serialize;

pub use spede::{
    parse_spedescript, run_spedescript, Arm, Declaration, Expression, Label, Literal, Program,
    SpedeError, SpedeRun, Statement,
};
pub use translator::{translate, translate_as};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Step {
    Sql {
        korso: String,
        statements: Vec<String>,
        effect: Effect,
        action: Action,
        table: Option<String>,
        unique_rows: Option<UniqueRows>,
    },
    Message {
        level: Level,
        message: String,
    },
    Raise {
        message: Option<String>,
    },
    EndSession {
        message: String,
    },
    Try {
        body: Vec<Step>,
        handler: Vec<Step>,
    },
    If {
        condition: String,
        then: Vec<Step>,
        otherwise: Vec<Step>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    Read,
    Write,
    Delete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Read,
    Transaction,
    Insert,
    Update,
    Delete,
    Create,
    Alter,
    Drop,
    Truncate,
    Rename,
}

pub fn changed_tables(steps: &[Step]) -> Vec<(Action, Option<String>)> {
    let mut found = Vec::new();
    for step in steps {
        match step {
            Step::Sql { action, table, .. }
                if !matches!(action, Action::Read | Action::Transaction) =>
            {
                found.push((*action, table.clone()));
            }
            Step::Try { body, handler } => {
                found.extend(changed_tables(body));
                found.extend(changed_tables(handler));
            }
            Step::If {
                then, otherwise, ..
            } => {
                found.extend(changed_tables(then));
                found.extend(changed_tables(otherwise));
            }
            _ => {}
        }
    }
    found
}

pub fn strongest_effect(steps: &[Step]) -> Effect {
    steps
        .iter()
        .map(|step| match step {
            Step::Sql { effect, .. } => *effect,
            Step::Try { body, handler } => strongest_effect(body).max(strongest_effect(handler)),
            Step::If {
                then, otherwise, ..
            } => strongest_effect(then).max(strongest_effect(otherwise)),
            Step::Message { .. } | Step::Raise { .. } | Step::EndSession { .. } => Effect::Read,
        })
        .max()
        .unwrap_or(Effect::Read)
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Notice,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UniqueRows {
    pub ignore_case: bool,
    pub offset: u64,
    pub limit: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Error {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl Error {
    pub(crate) fn at(line: usize, column: usize, message: &str) -> Self {
        Error {
            message: message.to_string(),
            line,
            column,
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "line {}, column {}: {}",
            self.line, self.column, self.message
        )
    }
}

impl std::error::Error for Error {}
