use crate::lexer::{name_key, tokenize, Kind, Token};
use crate::{Action, Effect, Error, Level, Step, UniqueRows};

pub fn translate(source: &str, now: Option<&str>) -> Result<Vec<Step>, Error> {
    translate_as(source, now, None)
}

pub fn translate_as(
    source: &str,
    now: Option<&str>,
    owner: Option<&str>,
) -> Result<Vec<Step>, Error> {
    let tokens = tokenize(source)?;
    let mut translator = Translator {
        source,
        tokens,
        pos: 0,
        now: now.map(quote_text),
        owner: owner.map(quote_text),
        in_try: 0,
        blocks: 0,
    };
    translator.program()
}

type ValueRow = (usize, Vec<Option<String>>);

struct Translator<'a> {
    source: &'a str,
    tokens: Vec<Token>,
    pos: usize,
    now: Option<String>,
    owner: Option<String>,
    in_try: usize,
    blocks: usize,
}

const MAX_BLOCK_DEPTH: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Clause {
    From,
    Where,
    GroupBy,
    Having,
    OrderBy,
    Limit,
    Union,
    Returning,
}

struct Found {
    statements: Vec<String>,
    effect: Effect,
    action: Action,
    table: Option<String>,
    unique_rows: Option<UniqueRows>,
}

impl Found {
    fn new(statements: Vec<String>, effect: Effect, action: Action, table: Option<String>) -> Self {
        Found {
            statements,
            effect,
            action,
            table,
            unique_rows: None,
        }
    }
}

struct Body {
    text: String,
    clauses: Vec<(Clause, usize)>,
    unique: Option<bool>,
}

#[derive(Clone, Copy, PartialEq)]
enum Distinct {
    Outermost,
    Sql,
}

const PHRASES: &[(&[&str], &str, Option<Clause>)] = &[
    (
        &["MUT", "VAA", "NE", "PORUKAT", "JOIL"],
        "HAVING",
        Some(Clause::Having),
    ),
    (
        &["OTTAA", "VASEMMALT", "KAIKKI", "MESSIIN"],
        "LEFT JOIN",
        None,
    ),
    (
        &["OTTAA", "OIKEELT", "KAIKKI", "MESSIIN"],
        "RIGHT JOIN",
        None,
    ),
    (
        &["OTTAA", "IHAN", "KAIKKI", "MESSIIN"],
        "FULL OUTER JOIN",
        None,
    ),
    (&["OTTAA", "VAAN", "TUTUT", "MESSIIN"], "INNER JOIN", None),
    (&["EI", "AINASKAA", "ENEMPÄÄ", "KU"], "<=", None),
    (&["EI", "OO", "MIKÄÄ", "NÄIST"], "NOT IN", None),
    (
        &["JA", "SIT", "VIEL", "KAIKKI"],
        "UNION ALL",
        Some(Clause::Union),
    ),
    (&["KAIKKI", "KAIKKIEN", "KANS"], "CROSS JOIN", None),
    (
        &["JA", "NIINKU", "JÄRJESTYKSES"],
        "ORDER BY",
        Some(Clause::OrderBy),
    ),
    (&["JA", "SIT", "VIEL"], "UNION", Some(Clause::Union)),
    (
        &["JA", "NÄYTÄ", "VIEL"],
        "RETURNING",
        Some(Clause::Returning),
    ),
    (&["ON", "NIINKU", "AINASKI"], ">=", None),
    (&["EI", "NIINKU", "OO"], "<>", None),
    (&["ON", "VÄHÄ", "NIINKU"], "LIKE", None),
    (&["EI", "OO", "MITÄÄ"], "IS NULL", None),
    (&["ON", "JOKU", "NÄIST"], "IN", None),
    (&["ON", "JOSSAI", "VÄLIL"], "BETWEEN", None),
    (&["OTTAA", "MESSIIN"], "JOIN", None),
    (&["SILLEE", "ET"], "ON", None),
    (&["TÄN", "KAUTTA"], "USING", None),
    (&["TIETSÄ", "MISS"], "WHERE", Some(Clause::Where)),
    (&["PISTÄ", "PORUKOIHIN"], "GROUP BY", Some(Clause::GroupBy)),
    (&["JA", "TIETSÄ"], "AND", None),
    (&["MUT", "VAA"], "LIMIT", Some(Clause::Limit)),
    (&["SOVITAA", "ET"], "WITH", None),
    (&["ON", "NIINKU"], "=", None),
    (&["ENEMMÄ", "KU"], ">", None),
    (&["VÄHEMMÄ", "KU"], "<", None),
    (&["EI", "AINASKAA"], "<=", None),
    (&["ON", "JOTAI"], "IS NOT NULL", None),
    (&["EI", "KYL"], "NOT", None),
    (&["TAI", "SIT"], "OR", None),
    (&["TOST"], "FROM", Some(Clause::From)),
    (&["NIINKU"], "AS", None),
    (&["AINASKI"], ">=", None),
    (&["VÄHÄ"], "LIKE", None),
    (&["LÖYTYY"], "EXISTS", None),
    (&["YLÖS"], "ASC", None),
    (&["ALAS"], "DESC", None),
    (&["JOO"], "1", None),
    (&["VITUT"], "0", None),
    (&["EMT"], "NULL", None),
];

const RESERVED: &[&str] = &[
    "MUT",
    "OTTAA",
    "KAIKKI",
    "SILLEE",
    "TÄN",
    "TIETSÄ",
    "PISTÄ",
    "JA",
    "TOST",
    "NIINKU",
    "YLÖS",
    "ALAS",
    "ON",
    "EI",
    "ENEMMÄ",
    "VÄHEMMÄ",
    "AINASKI",
    "VÄHÄ",
    "LÖYTYY",
    "TAI",
    "JOO",
    "VITUT",
    "EMT",
    "VALKKAA",
    "SOVITAA",
    "KATO",
    "JOS",
    "NII",
    "MUUTE",
    "HOMMA",
];

const FUNCTIONS: &[(&str, &str)] = &[
    ("MONTAKS", "count"),
    ("PALJONKS", "sum"),
    ("SUUNNILLEE", "avg"),
    ("PIENIN", "min"),
    ("ISOIN", "max"),
    ("PYÖRISTÄ", "round"),
    ("KUINKAPITKÄ", "length"),
    ("HUUDA", "upper"),
    ("KUISKAA", "lower"),
    ("LIIMAA", "concat"),
    ("PÄTKÄ", "substr"),
    ("SIISTI", "trim"),
    ("KELPAA", "coalesce"),
];

const TYPES: &[(&[&str], &str)] = &[
    (&["PISKUNEN", "NUMERO"], "SMALLINT"),
    (&["VITUNISO", "NUMERO"], "BIGINT"),
    (&["JOTAI", "SINNEPÄI"], "FLOAT"),
    (&["JOO", "TAI", "EI"], "BOOLEAN"),
    (&["NUMERO"], "INTEGER"),
    (&["PILKKUNUMERO"], "DECIMAL"),
    (&["LÄPPÄ"], "VARCHAR"),
    (&["SEPOSTUS"], "TEXT"),
    (&["MÖNTTI"], "BLOB"),
    (&["PÄIVÄ"], "DATE"),
    (&["AIKALEIMA"], "TIMESTAMP"),
];

const BLOCK_ENDS: &[&[&str]] = &[&["JOS", "KUSEE"], &["MUUTE"], &["HOMMA", "SELVÄ"]];

impl Translator<'_> {
    fn program(&mut self) -> Result<Vec<Step>, Error> {
        let mut steps = Vec::new();
        while self.pos < self.tokens.len() {
            if self.is_symbol(self.pos, ";") {
                self.pos += 1;
                continue;
            }
            if let Some(end) = BLOCK_ENDS.iter().find(|p| self.phrase_at(self.pos, p)) {
                return Err(self.error_at(
                    self.pos,
                    &format!("{} has no matching YRITÄ or JOS", end.join(" ")),
                ));
            }
            steps.push(self.statement()?);
            self.end_statement(true)?;
        }
        Ok(steps)
    }

    fn statements_until(&mut self, ends: &[&[&str]]) -> Result<Vec<Step>, Error> {
        let mut steps = Vec::new();
        loop {
            if self.pos >= self.tokens.len() {
                return Err(self.error_eof("the block is never closed with HOMMA SELVÄ"));
            }
            if ends.iter().any(|p| self.phrase_at(self.pos, p)) {
                return Ok(steps);
            }
            if let Some(end) = BLOCK_ENDS.iter().find(|p| self.phrase_at(self.pos, p)) {
                return Err(
                    self.error_at(self.pos, &format!("{} doesn't belong here", end.join(" ")))
                );
            }
            steps.push(self.statement()?);
            self.end_statement(false)?;
        }
    }

    fn end_statement(&mut self, end_of_input_allowed: bool) -> Result<(), Error> {
        if self.is_symbol(self.pos, ";") {
            self.pos += 1;
            return Ok(());
        }
        if self.pos >= self.tokens.len() && end_of_input_allowed {
            return Ok(());
        }
        if self.pos >= self.tokens.len() {
            return Err(self.error_eof("a statement needs ; at the end"));
        }
        Err(self.error_at(self.pos, "expected ; to end the statement"))
    }

    fn statement(&mut self) -> Result<Step, Error> {
        let start = self.pos;
        if self.eat(&["YRITÄ"]) {
            return self.try_block();
        }
        if self.eat(&["SAATANAN", "PERKELE"]) {
            let message = self.expression_to_statement_end(start)?;
            return Ok(Step::EndSession { message });
        }
        if self.eat(&["PERKELE"]) {
            let message = if self.at_statement_end() {
                None
            } else {
                Some(self.expression_to_statement_end(start)?)
            };
            return Ok(Step::Raise { message });
        }
        if self.eat(&["OHO"]) {
            let message = self.expression_to_statement_end(start)?;
            return Ok(Step::Message {
                level: Level::Notice,
                message,
            });
        }
        if self.eat(&["VOI", "VITTU"]) {
            let message = self.expression_to_statement_end(start)?;
            return Ok(Step::Message {
                level: Level::Warning,
                message,
            });
        }
        if self.phrase_at(self.pos, &["JOS"]) {
            self.pos += 1;
            return self.if_block();
        }
        self.sql_statement(start)
    }

    fn try_block(&mut self) -> Result<Step, Error> {
        self.enter_block()?;
        self.in_try += 1;
        let body = self.statements_until(&[&["JOS", "KUSEE"]])?;
        self.expect(&["JOS", "KUSEE"])?;
        let handler = self.statements_until(&[&["HOMMA", "SELVÄ"]])?;
        self.expect(&["HOMMA", "SELVÄ"])?;
        self.in_try -= 1;
        self.blocks -= 1;
        Ok(Step::Try { body, handler })
    }

    fn enter_block(&mut self) -> Result<(), Error> {
        if self.blocks >= MAX_BLOCK_DEPTH {
            return Err(self.error_at(
                self.pos.saturating_sub(1),
                "too many nested YRITÄ or JOS blocks",
            ));
        }
        self.blocks += 1;
        Ok(())
    }

    fn if_block(&mut self) -> Result<Step, Error> {
        self.enter_block()?;
        let condition_start = self.pos;
        let condition_end = self.find_then()?;
        let condition = self
            .body(condition_start, condition_end, Distinct::Sql)?
            .text;
        self.pos = condition_end + 1;
        let then = self.statements_until(&[&["MUUTE"], &["HOMMA", "SELVÄ"]])?;
        let otherwise = if self.eat(&["MUUTE"]) {
            self.statements_until(&[&["HOMMA", "SELVÄ"]])?
        } else {
            Vec::new()
        };
        self.expect(&["HOMMA", "SELVÄ"])?;
        self.blocks -= 1;
        Ok(Step::If {
            condition,
            then,
            otherwise,
        })
    }

    fn find_then(&self) -> Result<usize, Error> {
        let mut depth = 0usize;
        let mut open_cases = 0usize;
        let mut i = self.pos;
        while i < self.tokens.len() {
            if self.is_symbol(i, "(") {
                depth += 1;
            } else if self.is_symbol(i, ")") {
                depth = depth.saturating_sub(1);
            } else if self.is_symbol(i, ";") && depth == 0 {
                break;
            } else if self.phrase_at(i, &["KATO", "JOS"]) {
                open_cases += 1;
            } else if self.phrase_at(i, &["HOMMA", "SELVÄ"]) && open_cases > 0 {
                open_cases -= 1;
            } else if self.phrase_at(i, &["NII"]) && depth == 0 && open_cases == 0 {
                return Ok(i);
            }
            i += 1;
        }
        Err(self.error_at(
            self.pos.saturating_sub(1),
            "JOS needs NII after its condition",
        ))
    }

    fn expression_to_statement_end(&mut self, start: usize) -> Result<String, Error> {
        let end = self.statement_end();
        if end == self.pos {
            return Err(self.error_at(start, "this needs a message"));
        }
        let text = self.body(self.pos, end, Distinct::Sql)?.text;
        self.pos = end;
        Ok(text)
    }

    fn sql_statement(&mut self, start: usize) -> Result<Step, Error> {
        let end = self.statement_end();
        let found = self.sql_statement_kind(start, end)?;
        if self.pos != end {
            return Err(self.error_at(self.pos, "unexpected words at the end of the statement"));
        }
        let korso = self.korso_text(start, end);
        Ok(Step::Sql {
            korso,
            statements: found.statements,
            effect: found.effect,
            action: found.action,
            table: found.table,
            unique_rows: found.unique_rows,
        })
    }

    fn sql_statement_kind(&mut self, start: usize, end: usize) -> Result<Found, Error> {
        if self.phrase_at(start, &["VALKKAA"]) || self.phrase_at(start, &["SOVITAA", "ET"]) {
            let (sql, unique) = self.query(start, end)?;
            return Ok(Found {
                unique_rows: unique,
                ..Found::new(vec![sql], Effect::Read, Action::Read, None)
            });
        }
        let transaction = self.transaction_statement(end)?;
        if let Some(sql) = transaction {
            if self.in_try > 0 {
                return Err(self.error_at(start, "transaction control isn't allowed inside YRITÄ"));
            }
            return Ok(Found::new(
                vec![sql],
                Effect::Write,
                Action::Transaction,
                None,
            ));
        }
        if self.eat(&["SELITÄ", "NY"]) {
            if self.phrase_at(self.pos, &["IHAN", "OIKEESTI"]) {
                return Err(self.error_at(
                    self.pos,
                    "SELITÄ NY IHAN OIKEESTI isn't supported by this engine",
                ));
            }
            let body = self.body(self.pos, end, Distinct::Sql)?;
            self.pos = end;
            return Ok(Found::new(
                vec![format!("EXPLAIN {}", body.text)],
                Effect::Read,
                Action::Read,
                None,
            ));
        }
        if self.eat(&["PAA"]) {
            let (statements, table) = self.insert(end)?;
            return Ok(Found::new(
                statements,
                Effect::Write,
                Action::Insert,
                Some(table),
            ));
        }
        if self.eat(&["VAIHA"]) {
            let (sql, table) = self.update(end)?;
            return Ok(Found::new(
                vec![sql],
                Effect::Write,
                Action::Update,
                Some(table),
            ));
        }
        if self.eat(&["VIE"]) {
            let (sql, table) = self.delete(end)?;
            return Ok(Found::new(
                vec![sql],
                Effect::Delete,
                Action::Delete,
                Some(table),
            ));
        }
        if self.eat(&["KORJAA"]) {
            return self.alter(end);
        }
        if self.eat(&["DUUNAA"]) {
            let (sql, table) = self.create(end)?;
            return Ok(Found::new(
                vec![sql],
                Effect::Write,
                Action::Create,
                Some(table),
            ));
        }
        if self.eat(&["HEIVAA", "TAULU"]) {
            let (sql, table) = self.drop_table()?;
            return Ok(Found::new(
                vec![sql],
                Effect::Delete,
                Action::Drop,
                Some(table),
            ));
        }
        if self.eat(&["VEDÄ", "TAULU"]) {
            let table = self.table_name()?;
            self.expect(&["TYHJÄX"])?;
            return Ok(Found::new(
                vec![format!("DELETE FROM {table}")],
                Effect::Delete,
                Action::Truncate,
                Some(unquote(&table)),
            ));
        }
        if self.eat(&["RISTI", "UUSIX"]) {
            let table = self.table_name()?;
            self.expect(&["NIINKU"])?;
            let new_name = self.name()?;
            return Ok(Found::new(
                vec![format!("ALTER TABLE {table} RENAME TO {new_name}")],
                Effect::Delete,
                Action::Rename,
                Some(unquote(&table)),
            ));
        }
        Err(self.error_at(
            start,
            &format!("a statement can't start with {}", self.tokens[start].text),
        ))
    }

    fn transaction_statement(&mut self, end: usize) -> Result<Option<String>, Error> {
        let sql = if self.eat(&["NY", "LÄHTEE"]) {
            "BEGIN".to_string()
        } else if self.eat(&["SE", "ON", "SIIN"]) {
            "COMMIT".to_string()
        } else if self.eat(&["EIKU", "TAKAS", "TOHO"]) {
            format!("ROLLBACK TO {}", self.name()?)
        } else if self.eat(&["EIKU"]) {
            "ROLLBACK".to_string()
        } else if self.eat(&["MUISTA", "TÄÄ"]) {
            format!("SAVEPOINT {}", self.name()?)
        } else if self.eat(&["UNOHA", "TÄÄ"]) {
            format!("RELEASE {}", self.name()?)
        } else {
            return Ok(None);
        };
        if self.pos != end {
            return Err(self.error_at(self.pos, "unexpected words after the transaction statement"));
        }
        Ok(Some(sql))
    }

    fn query(&mut self, start: usize, end: usize) -> Result<(String, Option<UniqueRows>), Error> {
        let body = self.body(start, end, Distinct::Outermost)?;
        self.pos = end;
        let Some(ignore_case) = body.unique else {
            return Ok((body.text, None));
        };
        let Some(limit_at) = position(&body.clauses, Clause::Limit) else {
            return Ok((
                body.text,
                Some(UniqueRows {
                    ignore_case,
                    offset: 0,
                    limit: None,
                }),
            ));
        };
        let limit_end = next_clause_after(&body.clauses, limit_at, body.text.len());
        let limit_text = body.text[limit_at..limit_end]
            .trim()
            .trim_start_matches("LIMIT")
            .trim();
        let numbers: Vec<Option<u64>> = limit_text
            .split(',')
            .map(|n| n.trim().parse().ok())
            .collect();
        let (offset, limit) = match numbers.as_slice() {
            [Some(limit)] => (0, *limit),
            [Some(offset), Some(limit)] => (*offset, *limit),
            _ => {
                return Err(self.error_at(start, "with VALKKAA NIINKU, MUT VAA needs plain numbers"))
            }
        };
        let text = format!(
            "{}{}",
            body.text[..limit_at].trim_end(),
            &body.text[limit_end..]
        );
        Ok((
            text.trim().to_string(),
            Some(UniqueRows {
                ignore_case,
                offset,
                limit: Some(limit),
            }),
        ))
    }

    fn insert(&mut self, end: usize) -> Result<(Vec<String>, String), Error> {
        let or_ignore = self.eat(&["VITTU"]);
        if self.phrase_at(self.pos, &["SIT"]) {
            return Err(self.error_at(
                self.pos,
                "PAA SIT (queue for later) isn't supported by this engine",
            ));
        }
        self.eat(&["NY"]);
        let table = self.table_name()?;
        let columns = if self.is_symbol(self.pos, "(") {
            Some(self.name_list()?)
        } else {
            None
        };
        let head = if or_ignore {
            "INSERT OR IGNORE INTO"
        } else {
            "INSERT INTO"
        };
        if !self.eat(&["NÄÄ", "VITUN"]) {
            let body = self.body(self.pos, end, Distinct::Sql)?;
            self.pos = end;
            let columns = columns
                .map(|c| format!(" ({})", c.join(", ")))
                .unwrap_or_default();
            return Ok((
                vec![format!("{head} {table}{columns} {}", body.text)],
                unquote(&table),
            ));
        }
        let rows = self.value_rows(end)?;
        let returning = if self.pos < end {
            if !self.phrase_at(self.pos, &["JA", "NÄYTÄ", "VIEL"]) {
                return Err(self.error_at(
                    self.pos,
                    "expected JA NÄYTÄ VIEL or the end of the statement",
                ));
            }
            format!(" {}", self.body(self.pos, end, Distinct::Sql)?.text)
        } else {
            String::new()
        };
        self.pos = end;
        let statements = self.insert_statements(head, &table, columns, rows, &returning)?;
        Ok((statements, unquote(&table)))
    }

    fn value_rows(&mut self, end: usize) -> Result<Vec<ValueRow>, Error> {
        let mut rows = Vec::new();
        loop {
            let row_start = self.pos;
            if !self.is_symbol(self.pos, "(") {
                return Err(self.error_at(self.pos, "expected ( to start a row of values"));
            }
            let close = self.matching_paren(self.pos)?;
            let mut values = Vec::new();
            for (from, to) in self.split_commas(self.pos + 1, close) {
                if from == to {
                    return Err(self.error_at(from, "a value is missing"));
                }
                if to - from == 1 && self.phrase_at(from, &["TIETSÄ"]) {
                    values.push(None);
                } else {
                    values.push(Some(self.body(from, to, Distinct::Sql)?.text));
                }
            }
            rows.push((row_start, values));
            self.pos = close + 1;
            if self.pos < end && self.is_symbol(self.pos, ",") {
                self.pos += 1;
                continue;
            }
            return Ok(rows);
        }
    }

    fn insert_statements(
        &self,
        head: &str,
        table: &str,
        columns: Option<Vec<String>>,
        rows: Vec<(usize, Vec<Option<String>>)>,
        returning: &str,
    ) -> Result<Vec<String>, Error> {
        if let Some(columns) = &columns {
            if let Some((at, _)) = rows
                .iter()
                .find(|(_, values)| values.len() != columns.len())
            {
                return Err(self.error_at(
                    *at,
                    &format!(
                        "this row has a different number of values than the {} columns",
                        columns.len()
                    ),
                ));
            }
        }
        let uses_default = rows
            .iter()
            .any(|(_, values)| values.iter().any(Option::is_none));
        let Some(columns) = columns else {
            if let Some((at, _)) = rows
                .iter()
                .find(|(_, values)| values.iter().any(Option::is_none))
            {
                return Err(self.error_at(
                    *at,
                    "TIETSÄ as a value needs a column list after the table name",
                ));
            }
            let values: Vec<String> = rows.iter().map(|(_, v)| row_sql(v)).collect();
            return Ok(vec![format!(
                "{head} {table} VALUES {}{returning}",
                values.join(", ")
            )]);
        };
        if !uses_default {
            let values: Vec<String> = rows.iter().map(|(_, v)| row_sql(v)).collect();
            return Ok(vec![format!(
                "{head} {table} ({}) VALUES {}{returning}",
                columns.join(", "),
                values.join(", ")
            )]);
        }
        let mut statements = Vec::new();
        let mut group: Vec<&Vec<Option<String>>> = Vec::new();
        let pattern = |values: &Vec<Option<String>>| {
            values.iter().map(Option::is_some).collect::<Vec<bool>>()
        };
        for (_, values) in &rows {
            if group
                .first()
                .is_some_and(|first| pattern(first) != pattern(values))
            {
                statements.push(grouped_insert(head, table, &columns, &group, returning));
                group.clear();
            }
            group.push(values);
        }
        statements.push(grouped_insert(head, table, &columns, &group, returning));
        Ok(statements.into_iter().flatten().collect())
    }

    fn update(&mut self, end: usize) -> Result<(String, String), Error> {
        let table = self.table_name()?;
        self.expect(&["PISTÄ"])?;
        let body = self.body(self.pos, end, Distinct::Sql)?;
        self.pos = end;
        self.check_write_clauses(&body, end)?;
        Ok((
            limited_write(&format!("UPDATE {table} SET"), &table, &body),
            unquote(&table),
        ))
    }

    fn delete(&mut self, end: usize) -> Result<(String, String), Error> {
        self.eat(&["NY"]);
        if self.phrase_at(self.pos, &["VITTUUN"]) {
            return Err(self.error_at(
                self.pos,
                "VIE VITTUUN (reduced synchronization) isn't supported by this engine",
            ));
        }
        self.expect(&["TOST"])?;
        let table = self.table_name()?;
        let body = self.body(self.pos, end, Distinct::Sql)?;
        self.pos = end;
        self.check_write_clauses(&body, end)?;
        Ok((
            limited_write(&format!("DELETE FROM {table}"), &table, &body),
            unquote(&table),
        ))
    }

    fn check_write_clauses(&self, body: &Body, end: usize) -> Result<(), Error> {
        let order = [
            Clause::Where,
            Clause::OrderBy,
            Clause::Limit,
            Clause::Returning,
        ];
        let mut last = 0;
        for (clause, _) in &body.clauses {
            let Some(rank) = order.iter().position(|c| c == clause) else {
                return Err(self.error_at(end.saturating_sub(1), "VAIHA and VIE only take TIETSÄ MISS, JA NIINKO JÄRJESTYKSES, MUT VAA and JA NÄYTÄ VIEL"));
            };
            if rank < last {
                return Err(self.error_at(
                    end.saturating_sub(1),
                    "VAIHA and VIE need their parts in this order: TIETSÄ MISS, JA NIINKO JÄRJESTYKSES, MUT VAA, JA NÄYTÄ VIEL",
                ));
            }
            last = rank;
        }
        Ok(())
    }

    fn alter(&mut self, end: usize) -> Result<Found, Error> {
        self.eat(&["NY"]);
        if self.phrase_at(self.pos, &["SAATANA"]) {
            return Err(self.error_at(
                self.pos,
                "KORJAA SAATANA (reduced synchronization) isn't supported by this engine",
            ));
        }
        let table = self.table_name()?;
        self.expect(&["TOTANOIN", "LAIT", "NIINKU"])?;
        let column = self.name()?;
        if self.eat(&["VITTUU"]) {
            return Ok(Found::new(
                vec![format!("ALTER TABLE {table} DROP COLUMN {column}")],
                Effect::Delete,
                Action::Alter,
                Some(unquote(&table)),
            ));
        }
        if self.phrase_at(self.pos, &["UUSIX"]) {
            return Err(self.error_at(
                self.pos,
                "UUSIX isn't supported yet: it would lose the column's other rules",
            ));
        }
        let definition = self.column_definition(column, end)?;
        if self.phrase_at(self.pos, &["TOHO"]) || self.phrase_at(self.pos, &["TÄHÄ"]) {
            return Err(self.error_at(
                self.pos,
                "this engine always adds new columns last, so TOHO and TÄHÄ can't be used",
            ));
        }
        Ok(Found::new(
            vec![format!("ALTER TABLE {table} ADD COLUMN {definition}")],
            Effect::Write,
            Action::Alter,
            Some(unquote(&table)),
        ))
    }

    fn create(&mut self, end: usize) -> Result<(String, String), Error> {
        if self.phrase_at(self.pos, &["KANTA"]) {
            return Err(self.error_at(
                self.pos,
                "DUUNAA KANTA isn't supported: this engine has one database per connection",
            ));
        }
        if self.eat(&["TAULU"]) {
            let if_not_exists = if self.eat(&["JOS", "EI", "VIEL", "OO"]) {
                " IF NOT EXISTS"
            } else {
                ""
            };
            let table = self.table_name()?;
            let definitions = self.table_definitions()?;
            return Ok((
                format!("CREATE TABLE{if_not_exists} {table} ({definitions})"),
                unquote(&table),
            ));
        }
        if self.eat(&["OIKOTIE"]) {
            let index = self.name()?;
            self.expect(&["TOST"])?;
            let table = self.table_name()?;
            let columns = self.name_list()?;
            return Ok((
                format!("CREATE INDEX {index} ON {table} ({})", columns.join(", ")),
                unquote(&table),
            ));
        }
        if self.eat(&["MAISEMA"]) {
            let view = self.name()?;
            self.expect(&["NIINKU"])?;
            let body = self.body(self.pos, end, Distinct::Sql)?;
            self.pos = end;
            return Ok((
                format!("CREATE VIEW {view} AS {}", body.text),
                unquote(&view),
            ));
        }
        Err(self.error_at(self.pos, "DUUNAA needs TAULU, OIKOTIE or MAISEMA"))
    }

    fn drop_table(&mut self) -> Result<(String, String), Error> {
        let if_exists = if self.eat(&["JOS", "LÖYTYY"]) {
            " IF EXISTS"
        } else {
            ""
        };
        let table = self.table_name()?;
        self.expect(&["VITTUUN"])?;
        Ok((format!("DROP TABLE{if_exists} {table}"), unquote(&table)))
    }

    fn table_definitions(&mut self) -> Result<String, Error> {
        if !self.is_symbol(self.pos, "(") {
            return Err(self.error_at(self.pos, "expected ( with the column definitions"));
        }
        let close = self.matching_paren(self.pos)?;
        self.pos += 1;
        let mut definitions = Vec::new();
        loop {
            if self.eat(&["LAINATTU", "AVAIN"]) {
                let columns = self.name_list()?;
                self.expect(&["VIITTAA", "TOHO"])?;
                let table = self.table_name()?;
                let targets = self.name_list()?;
                definitions.push(format!(
                    "FOREIGN KEY ({}) REFERENCES {table} ({})",
                    columns.join(", "),
                    targets.join(", ")
                ));
            } else {
                let column = self.name()?;
                definitions.push(self.column_definition(column, close)?);
            }
            if self.is_symbol(self.pos, ",") && self.pos < close {
                self.pos += 1;
                continue;
            }
            if self.pos != close {
                return Err(self.error_at(self.pos, "expected , or ) after the column definition"));
            }
            self.pos = close + 1;
            return Ok(definitions.join(", "));
        }
    }

    fn column_definition(&mut self, column: String, end: usize) -> Result<String, Error> {
        let mut parts = vec![column, self.type_name()?];
        while self.pos < end
            && !self.is_symbol(self.pos, ",")
            && !self.phrase_at(self.pos, &["TOHO"])
            && !self.phrase_at(self.pos, &["TÄHÄ"])
        {
            let rule = self.column_rule(parts.last().map(String::as_str))?;
            parts.push(rule);
        }
        Ok(parts.join(" "))
    }

    fn column_rule(&mut self, previous: Option<&str>) -> Result<String, Error> {
        if self.eat(&["PÄÄAVAIN"]) {
            return Ok("PRIMARY KEY".to_string());
        }
        if self.eat(&["PAKKO", "OLLA"]) {
            return Ok("NOT NULL".to_string());
        }
        if self.eat(&["AINOO", "LAATUAAN"]) {
            return Ok("UNIQUE".to_string());
        }
        if self.phrase_at(self.pos, &["AINA", "YKS", "LISÄÄ"]) {
            if previous != Some("PRIMARY KEY") {
                return Err(self.error_at(
                    self.pos,
                    "this engine needs PÄÄAVAIN right before AINA YKS LISÄÄ",
                ));
            }
            self.pos += 3;
            return Ok("AUTOINCREMENT".to_string());
        }
        if self.eat(&["TIETSÄ"]) {
            let from = self.pos;
            let to = self.single_value_end(from)?;
            let value = self.body(from, to, Distinct::Sql)?.text;
            self.pos = to;
            return Ok(format!("DEFAULT ({value})"));
        }
        if self.eat(&["KATO", "ET"]) {
            if !self.is_symbol(self.pos, "(") {
                return Err(self.error_at(self.pos, "KATO ET needs its condition in parentheses"));
            }
            let close = self.matching_paren(self.pos)?;
            let condition = self.body(self.pos + 1, close, Distinct::Sql)?.text;
            self.pos = close + 1;
            return Ok(format!("CHECK ({condition})"));
        }
        if self.eat(&["VIITTAA", "TOHO"]) {
            let table = self.table_name()?;
            let columns = if self.is_symbol(self.pos, "(") {
                format!(" ({})", self.name_list()?.join(", "))
            } else {
                String::new()
            };
            return Ok(format!("REFERENCES {table}{columns}"));
        }
        Err(self.error_at(
            self.pos,
            &format!("{} isn't a column rule", self.describe(self.pos)),
        ))
    }

    fn type_name(&mut self) -> Result<String, Error> {
        let (sql, next) = self.type_name_at(self.pos)?;
        self.pos = next;
        Ok(sql)
    }

    fn type_name_at(&self, start: usize) -> Result<(String, usize), Error> {
        let mut pos = start;
        let base = if let Some((phrase, sql)) = TYPES.iter().find(|(p, _)| self.phrase_at(pos, p)) {
            pos += phrase.len();
            sql.to_string()
        } else if self.is_plain_type_word(pos) {
            pos += 1;
            self.tokens[pos - 1].text.to_uppercase()
        } else {
            return Err(self.error_at(
                pos,
                &format!("expected a type, found {}", self.describe(pos)),
            ));
        };
        if !self.is_symbol(pos, "(") {
            return Ok((base, pos));
        }
        let close = self.matching_paren(pos)?;
        let mut size = Vec::new();
        for i in pos + 1..close {
            let token = &self.tokens[i];
            if token.kind != Kind::Number && !(token.kind == Kind::Symbol && token.text == ",") {
                return Err(self.error_at(i, "a type size can only contain numbers"));
            }
            size.push(token.text.clone());
        }
        Ok((
            format!("{base}({})", size.join("").replace(',', ", ")),
            close + 1,
        ))
    }

    fn is_plain_type_word(&self, i: usize) -> bool {
        let Some(token) = self.tokens.get(i) else {
            return false;
        };
        token.kind == Kind::Word
            && !self.is_keyword_start(i)
            && !RESERVED.contains(&token.key.as_str())
            && !SQL_KEYWORDS.contains(&token.text.to_uppercase().as_str())
    }

    fn is_keyword_start(&self, i: usize) -> bool {
        [
            "PÄÄAVAIN",
            "PAKKO",
            "AINOO",
            "AINA",
            "TIETSÄ",
            "KATO",
            "VIITTAA",
            "TOHO",
            "TÄHÄ",
        ]
        .iter()
        .any(|k| self.phrase_at(i, &[k]))
    }

    fn single_value_end(&self, from: usize) -> Result<usize, Error> {
        let mut i = from;
        if self.is_symbol(i, "-") || self.is_symbol(i, "+") {
            i += 1;
        }
        if i >= self.tokens.len() {
            return Err(self.error_eof("TIETSÄ needs a value"));
        }
        if self.is_symbol(i, "(") {
            return Ok(self.matching_paren(i)? + 1);
        }
        if self.kind_at(i) == Some(&Kind::Word) && self.is_symbol(i + 1, "(") {
            return Ok(self.matching_paren(i + 1)? + 1);
        }
        Ok(i + 1)
    }

    fn body(&self, from: usize, to: usize, distinct: Distinct) -> Result<Body, Error> {
        let mut out = Output::default();
        let mut clauses: Vec<(Clause, usize)> = Vec::new();
        let mut unique = None;
        let mut closers: Vec<String> = Vec::new();
        let mut cast_depths: Vec<usize> = Vec::new();
        let mut case_depths: Vec<usize> = Vec::new();
        let mut selects_at_top = 0;
        let mut i = from;
        while i < to {
            let depth = closers.len();
            let token = &self.tokens[i];
            match token.kind {
                Kind::Symbol if token.text == "(" => {
                    out.push("(");
                    closers.push(")".to_string());
                    i += 1;
                }
                Kind::Symbol if token.text == ")" => {
                    let Some(closer) = closers.pop() else {
                        return Err(self.error_at(i, "this ) has no matching ("));
                    };
                    if cast_depths.last() == Some(&depth) {
                        cast_depths.pop();
                    }
                    out.push_tight(&closer);
                    i += 1;
                }
                Kind::Symbol if token.text == ";" => return Err(self.error_at(i, "unexpected ;")),
                Kind::Symbol if token.text == "." => {
                    out.push_tight(".");
                    out.glue_next();
                    i += 1;
                }
                Kind::Symbol if token.text == "-" && self.is_limit_value(&clauses, &out, depth) => {
                    return Err(self.error_at(i, "MUT VAA needs numbers that aren't negative"));
                }
                Kind::Symbol | Kind::Number | Kind::Parameter | Kind::Text => {
                    out.push(&token.text);
                    i += 1;
                }
                Kind::QuotedName => {
                    out.push(&quote_name(&token.key));
                    i += 1;
                }
                Kind::Word => {
                    if self.phrase_at(i, &["VALKKAA"]) {
                        out.push("SELECT");
                        i += 1;
                        if depth == 0 {
                            selects_at_top += 1;
                        }
                        if self.phrase_at(i, &["NIINKU"]) {
                            let case_matters = self.phrase_at(i + 1, &["VITTU"]);
                            if depth == 0 && distinct == Distinct::Outermost {
                                if selects_at_top > 1
                                    || clauses.iter().any(|(c, _)| *c == Clause::Union)
                                {
                                    return Err(self.error_at(
                                        i,
                                        "NIINKU can't be combined with JA SIT VIEL here",
                                    ));
                                }
                                unique = Some(!case_matters);
                            } else if case_matters {
                                out.push("DISTINCT");
                            } else {
                                return Err(self.error_at(
                                    i,
                                    "NIINKU without VITTU only works in the outermost VALKKAA",
                                ));
                            }
                            i += if case_matters { 2 } else { 1 };
                        }
                        continue;
                    }
                    if self.phrase_at(i, &["KATO", "JOS"]) {
                        out.push("CASE WHEN");
                        case_depths.push(depth);
                        i += 2;
                        continue;
                    }
                    if case_depths.last() == Some(&depth) {
                        if self.phrase_at(i, &["JOS"]) {
                            out.push("WHEN");
                            i += 1;
                            continue;
                        }
                        if self.phrase_at(i, &["NII"]) {
                            out.push("THEN");
                            i += 1;
                            continue;
                        }
                        if self.phrase_at(i, &["MUUTE"]) {
                            out.push("ELSE");
                            i += 1;
                            continue;
                        }
                        if self.phrase_at(i, &["HOMMA", "SELVÄ"]) {
                            out.push("END");
                            case_depths.pop();
                            i += 2;
                            continue;
                        }
                    }
                    if cast_depths.last() == Some(&depth) && self.phrase_at(i, &["NIINKU"]) {
                        out.push("AS");
                        let (type_sql, next) = self.type_name_at(i + 1)?;
                        if self.phrase_at(next, &["NIINKU"]) {
                            return Err(
                                self.error_at(next, "TEESIIT takes only one NIINKU and one type")
                            );
                        }
                        out.push(&type_sql);
                        i = next;
                        continue;
                    }
                    if let Some((phrase, sql, clause)) =
                        PHRASES.iter().find(|(p, _, _)| self.phrase_at(i, p))
                    {
                        if let Some(clause) = clause {
                            if depth == 0 {
                                self.check_clause(&clauses, *clause, i)?;
                                clauses.push((*clause, out.len()));
                            }
                        }
                        out.push(sql);
                        i += phrase.len();
                        continue;
                    }
                    if self.is_symbol(i + 1, "(") {
                        i = self.function(i, &mut out, &mut closers, &mut cast_depths)?;
                        continue;
                    }
                    if self.phrase_at(i, &["TIETSÄ"]) {
                        return Err(self.error_at(i, "TIETSÄ (default value) only works in NÄÄ VITUN rows and column definitions"));
                    }
                    if RESERVED.contains(&token.key.as_str()) {
                        return Err(self.error_at(i, &format!("{} doesn't fit here", token.text)));
                    }
                    out.push(&quote_name(&name_key(&token.text)));
                    i += 1;
                }
            }
        }
        if !closers.is_empty() {
            return Err(self.error_at(to.saturating_sub(1), "a ( is never closed"));
        }
        if !case_depths.is_empty() {
            return Err(self.error_at(
                to.saturating_sub(1),
                "KATO is never closed with HOMMA SELVÄ",
            ));
        }
        let mut body = Body {
            text: out.text,
            clauses,
            unique,
        };
        reorder_limit_before_order(&mut body);
        Ok(body)
    }

    fn function(
        &self,
        i: usize,
        out: &mut Output,
        closers: &mut Vec<String>,
        cast_depths: &mut Vec<usize>,
    ) -> Result<usize, Error> {
        let key = self.tokens[i].key.as_str();
        let constant = match key {
            "SAATANAST" => Some("9223372036854775807".to_string()),
            "SIMOSTI" => Some("100".to_string()),
            "NYT" => Some(
                self.now
                    .clone()
                    .unwrap_or_else(|| "CURRENT_TIMESTAMP".to_string()),
            ),
            "MINÄ" => Some(self.owner.clone().unwrap_or_else(|| "NULL".to_string())),
            "IHANSAMA" => Some("(abs(random()) / 9223372036854775808.0)".to_string()),
            _ => None,
        };
        if let Some(constant) = constant {
            if !self.is_symbol(i + 2, ")") {
                return Err(
                    self.error_at(i, &format!("{}() takes no arguments", self.tokens[i].text))
                );
            }
            out.push(&constant);
            return Ok(i + 3);
        }
        let (open, close) = match key {
            "TYHJII" => ("((".to_string(), ") IS NULL)".to_string()),
            "FIKSAA" => (
                "replace(replace(".to_string(),
                ", 'ks', 'x'), 'ts', 'z')".to_string(),
            ),
            "TEESIIT" => {
                cast_depths.push(closers.len() + 1);
                ("CAST(".to_string(), ")".to_string())
            }
            _ => {
                let name = FUNCTIONS
                    .iter()
                    .find(|(korso, _)| *korso == key)
                    .map(|(_, sql)| sql.to_string())
                    .unwrap_or_else(|| name_key(&self.tokens[i].text));
                if RESERVED.contains(&key) {
                    return Err(
                        self.error_at(i, &format!("{} doesn't fit here", self.tokens[i].text))
                    );
                }
                let upper = name.to_uppercase();
                if SQL_KEYWORDS.contains(&upper.as_str())
                    && !SQL_FUNCTIONS_NAMED_LIKE_KEYWORDS.contains(&upper.as_str())
                {
                    return Err(
                        self.error_at(i, &format!("{} isn't a function", self.tokens[i].text))
                    );
                }
                (format!("{name}("), ")".to_string())
            }
        };
        out.push(&open);
        out.glue_next();
        closers.push(close);
        Ok(i + 2)
    }

    fn check_clause(
        &self,
        clauses: &[(Clause, usize)],
        clause: Clause,
        i: usize,
    ) -> Result<(), Error> {
        if clause == Clause::Union || clause == Clause::From {
            return Ok(());
        }
        let since_union = clauses
            .iter()
            .rev()
            .take_while(|(c, _)| *c != Clause::Union);
        if since_union.into_iter().any(|(c, _)| *c == clause) {
            return Err(self.error_at(i, &format!("{} appears twice", self.tokens[i].text)));
        }
        Ok(())
    }

    fn is_limit_value(&self, clauses: &[(Clause, usize)], out: &Output, depth: usize) -> bool {
        if depth != 0 {
            return false;
        }
        let Some((Clause::Limit, at)) = clauses.last() else {
            return false;
        };
        let after = out.text[*at..]
            .trim_start()
            .trim_start_matches("LIMIT")
            .trim();
        after.is_empty() || after.ends_with(',')
    }

    fn table_name(&mut self) -> Result<String, Error> {
        let table = self.name()?;
        if self.is_symbol(self.pos, ".") {
            return Err(self.error_at(
                self.pos,
                "a table name can't have a . after it: there are no other databases here",
            ));
        }
        Ok(table)
    }

    fn name(&mut self) -> Result<String, Error> {
        let Some(token) = self.tokens.get(self.pos) else {
            return Err(self.error_eof("expected a name"));
        };
        let sql = match token.kind {
            Kind::QuotedName => quote_name(&token.key),
            Kind::Word if !RESERVED.contains(&token.key.as_str()) => {
                quote_name(&name_key(&token.text))
            }
            _ => {
                return Err(self.error_at(
                    self.pos,
                    &format!("expected a name, found {}", self.describe(self.pos)),
                ))
            }
        };
        self.pos += 1;
        Ok(sql)
    }

    fn name_list(&mut self) -> Result<Vec<String>, Error> {
        if !self.is_symbol(self.pos, "(") {
            return Err(self.error_at(self.pos, "expected ( with a list of names"));
        }
        self.pos += 1;
        let mut names = vec![self.name()?];
        while self.is_symbol(self.pos, ",") {
            self.pos += 1;
            names.push(self.name()?);
        }
        if !self.is_symbol(self.pos, ")") {
            return Err(self.error_at(self.pos, "expected , or ) in the list of names"));
        }
        self.pos += 1;
        Ok(names)
    }

    fn statement_end(&self) -> usize {
        let mut depth = 0usize;
        let mut i = self.pos;
        while i < self.tokens.len() {
            if self.is_symbol(i, "(") {
                depth += 1;
            } else if self.is_symbol(i, ")") {
                depth = depth.saturating_sub(1);
            } else if self.is_symbol(i, ";") && depth == 0 {
                return i;
            }
            i += 1;
        }
        i
    }

    fn at_statement_end(&self) -> bool {
        self.pos >= self.tokens.len() || self.is_symbol(self.pos, ";")
    }

    fn matching_paren(&self, open: usize) -> Result<usize, Error> {
        let mut depth = 0usize;
        for i in open..self.tokens.len() {
            if self.is_symbol(i, "(") {
                depth += 1;
            } else if self.is_symbol(i, ")") {
                depth -= 1;
                if depth == 0 {
                    return Ok(i);
                }
            }
        }
        Err(self.error_at(open, "this ( is never closed"))
    }

    fn split_commas(&self, from: usize, to: usize) -> Vec<(usize, usize)> {
        let mut parts = Vec::new();
        let mut depth = 0usize;
        let mut start = from;
        for i in from..to {
            if self.is_symbol(i, "(") {
                depth += 1;
            } else if self.is_symbol(i, ")") {
                depth -= 1;
            } else if self.is_symbol(i, ",") && depth == 0 {
                parts.push((start, i));
                start = i + 1;
            }
        }
        parts.push((start, to));
        parts
    }

    fn eat(&mut self, phrase: &[&str]) -> bool {
        if self.phrase_at(self.pos, phrase) {
            self.pos += phrase.len();
            return true;
        }
        false
    }

    fn expect(&mut self, phrase: &[&str]) -> Result<(), Error> {
        if self.eat(phrase) {
            return Ok(());
        }
        Err(self.error_at(
            self.pos,
            &format!(
                "expected {}, found {}",
                phrase.join(" "),
                self.describe(self.pos)
            ),
        ))
    }

    fn phrase_at(&self, i: usize, phrase: &[&str]) -> bool {
        phrase.iter().enumerate().all(|(n, word)| {
            self.tokens
                .get(i + n)
                .is_some_and(|t| t.kind == Kind::Word && t.key == *word)
        })
    }

    fn is_symbol(&self, i: usize, symbol: &str) -> bool {
        self.tokens
            .get(i)
            .is_some_and(|t| t.kind == Kind::Symbol && t.text == symbol)
    }

    fn kind_at(&self, i: usize) -> Option<&Kind> {
        self.tokens.get(i).map(|t| &t.kind)
    }

    fn describe(&self, i: usize) -> String {
        self.tokens
            .get(i)
            .map_or("the end".to_string(), |t| t.text.clone())
    }

    fn korso_text(&self, start: usize, end: usize) -> String {
        let from = self.tokens[start].start;
        let to = self.tokens[end.max(start + 1) - 1].end;
        self.source[from..to].to_string()
    }

    fn error_at(&self, i: usize, message: &str) -> Error {
        match self.tokens.get(i) {
            Some(t) => Error::at(t.line, t.column, message),
            None => self.error_eof(message),
        }
    }

    fn error_eof(&self, message: &str) -> Error {
        let line = self.source.lines().count().max(1);
        let column = self
            .source
            .lines()
            .last()
            .map_or(1, |l| l.chars().count() + 1);
        Error::at(line, column, message)
    }
}

fn row_sql(values: &[Option<String>]) -> String {
    let values: Vec<&str> = values
        .iter()
        .map(|v| v.as_deref().unwrap_or("DEFAULT"))
        .collect();
    format!("({})", values.join(", "))
}

fn grouped_insert(
    head: &str,
    table: &str,
    columns: &[String],
    rows: &[&Vec<Option<String>>],
    returning: &str,
) -> Vec<String> {
    let Some(first) = rows.first() else {
        return Vec::new();
    };
    let used: Vec<usize> = first
        .iter()
        .enumerate()
        .filter(|(_, v)| v.is_some())
        .map(|(n, _)| n)
        .collect();
    if used.is_empty() {
        return rows
            .iter()
            .map(|_| format!("{head} {table} DEFAULT VALUES{returning}"))
            .collect();
    }
    let names: Vec<&str> = used.iter().map(|n| columns[*n].as_str()).collect();
    let values: Vec<String> = rows
        .iter()
        .map(|row| {
            format!(
                "({})",
                used.iter()
                    .map(|n| row[*n].as_deref().unwrap_or("NULL"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
        .collect();
    vec![format!(
        "{head} {table} ({}) VALUES {}{returning}",
        names.join(", "),
        values.join(", ")
    )]
}

fn limited_write(head: &str, table: &str, body: &Body) -> String {
    let order = position(&body.clauses, Clause::OrderBy);
    let limit = position(&body.clauses, Clause::Limit);
    if order.is_none() && limit.is_none() {
        return format!("{head} {}", body.text).trim().to_string();
    }
    let first_sorting = order
        .into_iter()
        .chain(limit)
        .min()
        .unwrap_or(body.text.len());
    let returning_at = position(&body.clauses, Clause::Returning).unwrap_or(body.text.len());
    let where_at = position(&body.clauses, Clause::Where);
    let before_where = &body.text[..where_at.unwrap_or(first_sorting)];
    let filter = where_at.map_or("", |at| &body.text[at..first_sorting]);
    let sorting = &body.text[first_sorting..returning_at];
    let returning = &body.text[returning_at..];
    format!(
        "{head} {} WHERE rowid IN (SELECT rowid FROM {table} {} {}) {}",
        before_where.trim(),
        filter.trim(),
        sorting.trim(),
        returning.trim()
    )
    .replace("  ", " ")
    .replace(" )", ")")
    .trim()
    .to_string()
}

fn reorder_limit_before_order(body: &mut Body) {
    if body.clauses.iter().any(|(c, _)| *c == Clause::Union) {
        return;
    }
    let (Some(limit_at), Some(order_at)) = (
        position(&body.clauses, Clause::Limit),
        position(&body.clauses, Clause::OrderBy),
    ) else {
        return;
    };
    if limit_at > order_at
        || next_clause_after(&body.clauses, limit_at, body.text.len()) != order_at
    {
        return;
    }
    let order_end = next_clause_after(&body.clauses, order_at, body.text.len());
    let text = &body.text;
    let reordered = format!(
        "{} {} {}{}",
        text[..limit_at].trim_end(),
        text[order_at..order_end].trim(),
        text[limit_at..order_at].trim(),
        &text[order_end..]
    );
    let new_order_at = text[..limit_at].trim_end().len() + 1;
    let new_limit_at = new_order_at + text[order_at..order_end].trim().len() + 1;
    let new_rest_at = new_limit_at + text[limit_at..order_at].trim().len();
    for (clause, at) in body.clauses.iter_mut() {
        if *clause == Clause::OrderBy {
            *at = new_order_at;
        } else if *clause == Clause::Limit {
            *at = new_limit_at;
        } else if *at >= order_end {
            *at = *at - order_end + new_rest_at;
        }
    }
    body.clauses.sort_by_key(|(_, at)| *at);
    body.text = reordered;
}

fn position(clauses: &[(Clause, usize)], clause: Clause) -> Option<usize> {
    clauses
        .iter()
        .find(|(c, _)| *c == clause)
        .map(|(_, at)| *at)
}

fn next_clause_after(clauses: &[(Clause, usize)], at: usize, end: usize) -> usize {
    clauses
        .iter()
        .map(|(_, p)| *p)
        .filter(|p| *p > at)
        .min()
        .unwrap_or(end)
}

fn unquote(quoted: &str) -> String {
    String::from_utf8(unquote_bytes(quoted.as_bytes()))
        .expect("removing ASCII quotes keeps UTF-8 valid")
}

fn quote_name(name: &str) -> String {
    wrap_in_quotes(b'"', name)
}

fn quote_text(text: &str) -> String {
    wrap_in_quotes(b'\'', text)
}

fn wrap_in_quotes(quote: u8, inner: &str) -> String {
    String::from_utf8(wrap_bytes(quote, inner.as_bytes()))
        .expect("adding ASCII quotes keeps UTF-8 valid")
}

fn wrap_bytes(quote: u8, inner: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(inner.len() + 2);
    out.push(quote);
    for &byte in inner {
        out.push(byte);
        if byte == quote {
            out.push(quote);
        }
    }
    out.push(quote);
    out
}

fn unquote_bytes(quoted: &[u8]) -> Vec<u8> {
    let inner = match quoted {
        [b'"', inner @ .., b'"'] => inner,
        _ => quoted,
    };
    let mut out = Vec::with_capacity(inner.len());
    let mut i = 0;
    while i < inner.len() {
        out.push(inner[i]);
        if inner[i] == b'"' && inner.get(i + 1) == Some(&b'"') {
            i += 1;
        }
        i += 1;
    }
    out
}

#[derive(Default)]
struct Output {
    text: String,
    glued: bool,
}

impl Output {
    fn push(&mut self, piece: &str) {
        let space = !self.glued
            && !self.text.is_empty()
            && !self.text.ends_with(['(', ' '])
            && !piece.starts_with([')', ',']);
        if space {
            self.text.push(' ');
        }
        self.text.push_str(piece);
        self.glued = false;
    }

    fn push_tight(&mut self, piece: &str) {
        self.text.push_str(piece);
        self.glued = false;
    }

    fn glue_next(&mut self) {
        self.glued = true;
    }

    fn len(&self) -> usize {
        self.text.len()
    }
}

#[cfg(kani)]
mod proofs {
    use super::*;

    const N: usize = 4;

    fn undouble(inner: &[u8], quote: u8) -> Option<Vec<u8>> {
        let mut out = Vec::with_capacity(inner.len());
        let mut i = 0;
        while i < inner.len() {
            out.push(inner[i]);
            if inner[i] == quote {
                if inner.get(i + 1) != Some(&quote) {
                    return None;
                }
                i += 1;
            }
            i += 1;
        }
        Some(out)
    }

    fn any_bytes() -> ([u8; N], usize) {
        let bytes: [u8; N] = kani::any();
        let len: usize = kani::any_where(|n: &usize| *n <= N);
        (bytes, len)
    }

    #[kani::proof]
    #[kani::unwind(12)]
    fn quoted_text_is_one_closed_literal_holding_the_original() {
        let (bytes, len) = any_bytes();
        let input = &bytes[..len];
        let quoted = wrap_bytes(b'\'', input);
        assert!(quoted.len() >= 2 && quoted[0] == b'\'' && quoted[quoted.len() - 1] == b'\'');
        assert_eq!(
            undouble(&quoted[1..quoted.len() - 1], b'\'').as_deref(),
            Some(input)
        );
    }

    #[kani::proof]
    #[kani::unwind(12)]
    fn quoted_name_is_one_closed_name_and_unquotes_back() {
        let (bytes, len) = any_bytes();
        let input = &bytes[..len];
        let quoted = wrap_bytes(b'"', input);
        assert!(quoted.len() >= 2 && quoted[0] == b'"' && quoted[quoted.len() - 1] == b'"');
        assert_eq!(
            undouble(&quoted[1..quoted.len() - 1], b'"').as_deref(),
            Some(input)
        );
        assert_eq!(unquote_bytes(&quoted), input);
    }
}

const SQL_FUNCTIONS_NAMED_LIKE_KEYWORDS: &[&str] = &["REPLACE", "LIKE", "GLOB"];

const SQL_KEYWORDS: &[&str] = &[
    "ABORT",
    "ACTION",
    "ADD",
    "AFTER",
    "ALL",
    "ALTER",
    "ALWAYS",
    "ANALYZE",
    "AND",
    "AS",
    "ASC",
    "ATTACH",
    "AUTOINCREMENT",
    "BEFORE",
    "BEGIN",
    "BETWEEN",
    "BY",
    "CASCADE",
    "CASE",
    "CAST",
    "CHECK",
    "COLLATE",
    "COLUMN",
    "COMMIT",
    "CONCURRENT",
    "CONFLICT",
    "CONSTRAINT",
    "CREATE",
    "CROSS",
    "CURRENT",
    "CURRENT_DATE",
    "CURRENT_TIME",
    "CURRENT_TIMESTAMP",
    "DATABASE",
    "DEFAULT",
    "DEFERRABLE",
    "DEFERRED",
    "DELETE",
    "DESC",
    "DETACH",
    "DISTINCT",
    "DO",
    "DROP",
    "EACH",
    "ELSE",
    "END",
    "ESCAPE",
    "EXCEPT",
    "EXCLUDE",
    "EXCLUSIVE",
    "EXISTS",
    "EXPLAIN",
    "FAIL",
    "FILTER",
    "FIRST",
    "FOLLOWING",
    "FOR",
    "FOREIGN",
    "FROM",
    "FULL",
    "GENERATED",
    "GLOB",
    "GROUP",
    "GROUPS",
    "HAVING",
    "IF",
    "IGNORE",
    "IMMEDIATE",
    "IN",
    "INDEX",
    "INDEXED",
    "INITIALLY",
    "INNER",
    "INSERT",
    "INSTEAD",
    "INTERSECT",
    "INTO",
    "IS",
    "ISNULL",
    "JOIN",
    "KEY",
    "LAST",
    "LEFT",
    "LIKE",
    "LIMIT",
    "MATCH",
    "MATERIALIZED",
    "NATURAL",
    "NO",
    "NOT",
    "NOTHING",
    "NOTNULL",
    "NULL",
    "NULLS",
    "OF",
    "OFFSET",
    "ON",
    "OPTIMIZE",
    "OR",
    "ORDER",
    "OTHERS",
    "OUTER",
    "OVER",
    "PARTITION",
    "PLAN",
    "PRAGMA",
    "PRECEDING",
    "PRIMARY",
    "QUERY",
    "RAISE",
    "RANGE",
    "RECURSIVE",
    "REFERENCES",
    "REGEXP",
    "REINDEX",
    "RELEASE",
    "RENAME",
    "REPLACE",
    "RESTRICT",
    "RETURNING",
    "RIGHT",
    "ROLLBACK",
    "ROW",
    "ROWS",
    "SAVEPOINT",
    "SELECT",
    "SET",
    "TABLE",
    "TEMP",
    "TEMPORARY",
    "THEN",
    "TIES",
    "TO",
    "TRANSACTION",
    "TRIGGER",
    "TYPE",
    "UNBOUNDED",
    "UNION",
    "UNIQUE",
    "UPDATE",
    "USING",
    "VACUUM",
    "VALUES",
    "VIEW",
    "VIRTUAL",
    "WHEN",
    "WHERE",
    "WINDOW",
    "WITH",
    "WITHIN",
    "WITHOUT",
];
