#![no_main]

use korsosql_translate::{translate_as, Action, Step};
use libfuzzer_sys::fuzz_target;

const WRITE_WORDS: &[&str] =
    &["INSERT", "UPDATE", "DELETE", "DROP", "CREATE", "ALTER", "ATTACH", "DETACH", "PRAGMA", "VACUUM", "REINDEX"];

fuzz_target!(|data: &[u8]| {
    let Ok(source) = std::str::from_utf8(data) else {
        return;
    };
    let Ok(steps) = translate_as(source, Some("2026-12-16 12:00:00"), Some("0123456789abcdef")) else {
        return;
    };
    check_steps(&steps);
});

fn check_steps(steps: &[Step]) {
    for step in steps {
        match step {
            Step::Sql { statements, action, table, .. } => {
                for sql in statements {
                    check_statement(sql, *action, table.as_deref());
                }
            }
            Step::Try { body, handler } => {
                check_steps(body);
                check_steps(handler);
            }
            Step::If { condition, then, otherwise } => {
                check_expression(condition);
                check_steps(then);
                check_steps(otherwise);
            }
            Step::Message { message, .. } | Step::EndSession { message } => check_expression(message),
            Step::Raise { message } => {
                if let Some(message) = message {
                    check_expression(message);
                }
            }
        }
    }
}

fn check_statement(sql: &str, action: Action, table: Option<&str>) {
    let words = words_outside_quotes(sql);
    let first = words.first().map(String::as_str).unwrap_or("");
    let quoted_table = table.map(|t| format!("\"{}\"", t.replace('"', "\"\"")));
    let starts = |prefixes: &[&str]| {
        let quoted = quoted_table.as_deref().unwrap_or("");
        prefixes.iter().any(|p| sql.starts_with(&format!("{p} {quoted}")))
    };
    match action {
        Action::Read => {
            assert!(matches!(first, "SELECT" | "WITH" | "EXPLAIN"), "read starts with {first}: {sql}");
            for word in &words {
                assert!(!WRITE_WORDS.contains(&word.as_str()), "read contains {word}: {sql}");
            }
        }
        Action::Transaction => {
            assert!(matches!(first, "BEGIN" | "COMMIT" | "ROLLBACK" | "SAVEPOINT" | "RELEASE"), "{sql}");
        }
        Action::Insert => assert!(starts(&["INSERT INTO", "INSERT OR IGNORE INTO"]), "insert target: {sql}"),
        Action::Update => assert!(starts(&["UPDATE"]), "update target: {sql}"),
        Action::Delete | Action::Truncate => assert!(starts(&["DELETE FROM"]), "delete target: {sql}"),
        Action::Create => assert_eq!(first, "CREATE", "{sql}"),
        Action::Alter | Action::Rename => assert!(starts(&["ALTER TABLE"]), "alter target: {sql}"),
        Action::Drop => assert!(starts(&["DROP TABLE", "DROP TABLE IF EXISTS"]), "drop target: {sql}"),
    }
    if matches!(action, Action::Insert | Action::Update | Action::Delete | Action::Truncate) {
        for word in words.iter().skip(1) {
            assert!(
                !matches!(word.as_str(), "DROP" | "CREATE" | "ALTER" | "ATTACH" | "DETACH" | "PRAGMA" | "VACUUM"),
                "{action:?} contains {word}: {sql}"
            );
        }
    }
}

fn check_expression(sql: &str) {
    for word in words_outside_quotes(sql) {
        assert!(!WRITE_WORDS.contains(&word.as_str()), "expression contains {word}: {sql}");
    }
}

fn words_outside_quotes(sql: &str) -> Vec<String> {
    let chars: Vec<char> = sql.chars().collect();
    let mut words = Vec::new();
    let mut word = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\'' || c == '"' {
            flush(&mut word, &mut words);
            i += 1;
            loop {
                assert!(i < chars.len(), "a quoted part never closes: {sql}");
                if chars[i] == c {
                    if i + 1 < chars.len() && chars[i + 1] == c {
                        i += 2;
                        continue;
                    }
                    break;
                }
                i += 1;
            }
            i += 1;
            continue;
        }
        assert!(c != ';', "semicolon outside quotes: {sql}");
        assert!(!(c == '-' && chars.get(i + 1) == Some(&'-')), "line comment outside quotes: {sql}");
        assert!(!(c == '/' && chars.get(i + 1) == Some(&'*')), "block comment outside quotes: {sql}");
        if c.is_alphanumeric() || c == '_' {
            word.push(c);
        } else {
            flush(&mut word, &mut words);
        }
        i += 1;
    }
    flush(&mut word, &mut words);
    words
}

fn flush(word: &mut String, words: &mut Vec<String>) {
    if !word.is_empty() {
        words.push(word.to_uppercase());
        word.clear();
    }
}
