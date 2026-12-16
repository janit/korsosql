use serde::Serialize;

const MAX_SOURCE_BYTES: usize = 16 * 1024;
const MAX_OUTPUT_BYTES: usize = 16 * 1024;
const MAX_DEPTH: usize = 16;
const VOE_RAHMA: &str = "Voe rähmä";

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Program {
    pub declarations: Vec<Declaration>,
    pub main: Vec<Statement>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Declaration {
    pub name: String,
    pub value: Literal,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Literal {
    Suottaapi(i64),
    Suattaapi(String),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Statement {
    Helvata {
        value: Expression,
        line: usize,
    },
    VoeRahma {
        line: usize,
    },
    Nimittain {
        subject: Expression,
        arms: Vec<Arm>,
        line: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Arm {
    pub label: Label,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Label {
    SuattaapiOllaEtta(i64),
    VuanSuattaapiOlla,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Expression {
    Number(i64),
    Text(String),
    Variable(String),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SpedeRun {
    pub program: Program,
    pub output: String,
    pub exit_code: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SpedeError {
    pub message: String,
    pub line: usize,
}

pub fn run_spedescript(source: &str) -> Result<SpedeRun, SpedeError> {
    let program = parse_spedescript(source)?;
    let mut machine = Machine {
        program: &program,
        output: String::new(),
    };
    let exit_code = match machine.statements(&program.main)? {
        Flow::Exit(code) => code,
        Flow::Next | Flow::Break => 0,
    };
    let output = machine.output;
    Ok(SpedeRun {
        program,
        output,
        exit_code,
    })
}

pub fn parse_spedescript(source: &str) -> Result<Program, SpedeError> {
    if source.len() > MAX_SOURCE_BYTES {
        return Err(error(1, "ohjelma on liian iso"));
    }
    let tokens = tokenize(source)?;
    let mut parser = Parser { tokens, pos: 0 };
    parser.program()
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Word(String),
    Int(i64),
    Text(String),
    Open,
    Close,
}

fn tokenize(source: &str) -> Result<Vec<(Token, usize)>, SpedeError> {
    let mut tokens = Vec::new();
    let mut included = false;
    for (index, raw_line) in source.lines().enumerate() {
        let line = index + 1;
        let text = raw_line.trim();
        if text.starts_with('#') {
            if text != "#include \"spedescriptlib.hpp\"" || included {
                return Err(error(
                    line,
                    "ainoo sallittu rivi #-merkillä on #include \"spedescriptlib.hpp\"",
                ));
            }
            included = true;
            continue;
        }
        let chars: Vec<char> = raw_line.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if c.is_whitespace() {
                i += 1;
            } else if c == '(' {
                tokens.push((Token::Open, line));
                i += 1;
            } else if c == ')' {
                tokens.push((Token::Close, line));
                i += 1;
            } else if c == '"' {
                let (text, next) = string_literal(&chars, i + 1, line)?;
                tokens.push((Token::Text(text), line));
                i = next;
            } else if c.is_ascii_digit()
                || (c == '-' && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit()))
            {
                let start = i;
                i += 1;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
                let digits: String = chars[start..i].iter().collect();
                let value = digits
                    .parse::<i64>()
                    .map_err(|_| error(line, "luku on liian iso"))?;
                tokens.push((Token::Int(value), line));
            } else if c.is_ascii_alphabetic() || c == '_' {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                tokens.push((Token::Word(chars[start..i].iter().collect()), line));
            } else {
                return Err(error(line, &format!("outo merkki {c}")));
            }
        }
    }
    if !included {
        return Err(error(
            1,
            "ohjelmasta puuttuu #include \"spedescriptlib.hpp\"",
        ));
    }
    Ok(tokens)
}

fn string_literal(
    chars: &[char],
    mut i: usize,
    line: usize,
) -> Result<(String, usize), SpedeError> {
    let mut text = String::new();
    while i < chars.len() {
        match chars[i] {
            '"' => return Ok((text, i + 1)),
            '\\' => {
                let escaped = match chars.get(i + 1) {
                    Some('n') => '\n',
                    Some('t') => '\t',
                    Some('"') => '"',
                    Some('\\') => '\\',
                    _ => return Err(error(line, "tuntematon \\-merkintä merkkijonossa")),
                };
                text.push(escaped);
                i += 2;
            }
            c => {
                text.push(c);
                i += 1;
            }
        }
    }
    Err(error(line, "merkkijono jää auki"))
}

fn error(line: usize, message: &str) -> SpedeError {
    SpedeError {
        message: message.to_string(),
        line,
    }
}

struct Parser {
    tokens: Vec<(Token, usize)>,
    pos: usize,
}

impl Parser {
    fn program(&mut self) -> Result<Program, SpedeError> {
        let mut declarations: Vec<Declaration> = Vec::new();
        loop {
            if self.at_word("suottaapi") && self.word_at(self.pos + 1) == Some("olla") {
                self.pos += 2;
                let main = self.statements(0, false)?;
                self.expect_word("eheheh")?;
                if self.pos != self.tokens.len() {
                    return Err(self.error_here("ohjelma jatkuu vielä main-lohkon jälkeen"));
                }
                check_names(&main, &declarations)?;
                return Ok(Program { declarations, main });
            }
            if self.pos >= self.tokens.len() {
                return Err(self.error_here("ohjelmasta puuttuu suottaapi olla"));
            }
            let declaration = self.declaration()?;
            if declarations.iter().any(|d| d.name == declaration.name) {
                return Err(error(
                    declaration.line,
                    &format!("{} on jo määritelty", declaration.name),
                ));
            }
            declarations.push(declaration);
        }
    }

    fn declaration(&mut self) -> Result<Declaration, SpedeError> {
        let line = self.line();
        let integer = if self.at_word("suottaapi") {
            true
        } else if self.at_word("suattaapi") {
            false
        } else {
            return Err(self.error_here("odotin suottaapi- tai suattaapi-määrittelyä"));
        };
        self.pos += 1;
        let name = self.name()?;
        self.expect_word("olla_vuan")?;
        self.expect(Token::Open)?;
        let value = match (integer, self.next_token()?) {
            (true, Token::Int(n)) => Literal::Suottaapi(n),
            (false, Token::Text(t)) => Literal::Suattaapi(t),
            (true, _) => return Err(error(line, "suottaapi tarvii luvun")),
            (false, _) => return Err(error(line, "suattaapi tarvii merkkijonon")),
        };
        self.expect(Token::Close)?;
        Ok(Declaration { name, value, line })
    }

    fn statements(&mut self, depth: usize, in_switch: bool) -> Result<Vec<Statement>, SpedeError> {
        if depth > MAX_DEPTH {
            return Err(self.error_here("liian monta sisäkkäistä nimittain-lohkoa"));
        }
        let mut statements = Vec::new();
        loop {
            if self.pos >= self.tokens.len() {
                return Err(self.error_here("lohko jää auki: eheheh puuttuu"));
            }
            if self.at_word("eheheh")
                || self.at_word("suattaapi_olla_etta")
                || self.at_word("vuan_suattaapi_olla")
            {
                return Ok(statements);
            }
            statements.push(self.statement(depth, in_switch)?);
        }
    }

    fn statement(&mut self, depth: usize, in_switch: bool) -> Result<Statement, SpedeError> {
        let line = self.line();
        if self.at_word("helvata") {
            if !in_switch {
                return Err(self.error_here("helvata vaatii nimittain-lohkon, koska se on break"));
            }
            self.pos += 1;
            self.expect(Token::Open)?;
            let value = self.expression()?;
            self.expect(Token::Close)?;
            return Ok(Statement::Helvata { value, line });
        }
        if self.at_word("voe_rahma") {
            self.pos += 1;
            return Ok(Statement::VoeRahma { line });
        }
        if self.at_word("nimittain") {
            self.pos += 1;
            return self.switch(depth + 1, line);
        }
        Err(self.error_here("odotin helvata-, voe_rahma- tai nimittain-lausetta"))
    }

    fn switch(&mut self, depth: usize, line: usize) -> Result<Statement, SpedeError> {
        self.expect(Token::Open)?;
        let subject = self.expression()?;
        self.expect(Token::Close)?;
        let mut arms: Vec<Arm> = Vec::new();
        loop {
            if self.at_word("eheheh") {
                self.pos += 1;
                return Ok(Statement::Nimittain {
                    subject,
                    arms,
                    line,
                });
            }
            let label = if self.at_word("suattaapi_olla_etta") {
                self.pos += 1;
                self.expect(Token::Open)?;
                let value = match self.next_token()? {
                    Token::Int(n) => n,
                    _ => return Err(self.error_here("suattaapi_olla_etta tarvii luvun")),
                };
                self.expect(Token::Close)?;
                if arms
                    .iter()
                    .any(|a| a.label == Label::SuattaapiOllaEtta(value))
                {
                    return Err(
                        self.error_here(&format!("suattaapi_olla_etta ({value}) on jo käytetty"))
                    );
                }
                Label::SuattaapiOllaEtta(value)
            } else if self.at_word("vuan_suattaapi_olla") {
                self.pos += 1;
                if arms.iter().any(|a| a.label == Label::VuanSuattaapiOlla) {
                    return Err(self.error_here("vuan_suattaapi_olla voi olla vaan kerran"));
                }
                Label::VuanSuattaapiOlla
            } else {
                return Err(self.error_here(
                    "nimittain-lohkossa pitää olla suattaapi_olla_etta tai vuan_suattaapi_olla",
                ));
            };
            let body = self.statements(depth, true)?;
            arms.push(Arm { label, body });
        }
    }

    fn expression(&mut self) -> Result<Expression, SpedeError> {
        match self.next_token()? {
            Token::Int(n) => Ok(Expression::Number(n)),
            Token::Text(t) => Ok(Expression::Text(t)),
            Token::Word(name) if !is_keyword(&name) => Ok(Expression::Variable(name)),
            _ => Err(self.error_here("odotin arvoa")),
        }
    }

    fn name(&mut self) -> Result<String, SpedeError> {
        match self.next_token()? {
            Token::Word(name) if !is_keyword(&name) => Ok(name),
            _ => Err(self.error_here("odotin muuttujan nimeä")),
        }
    }

    fn next_token(&mut self) -> Result<Token, SpedeError> {
        let token = self
            .tokens
            .get(self.pos)
            .map(|(t, _)| t.clone())
            .ok_or_else(|| self.error_here("ohjelma loppuu kesken"))?;
        self.pos += 1;
        Ok(token)
    }

    fn expect(&mut self, wanted: Token) -> Result<(), SpedeError> {
        if self.tokens.get(self.pos).map(|(t, _)| t) == Some(&wanted) {
            self.pos += 1;
            return Ok(());
        }
        Err(self.error_here(if wanted == Token::Open {
            "odotin ("
        } else {
            "odotin )"
        }))
    }

    fn expect_word(&mut self, word: &str) -> Result<(), SpedeError> {
        if self.at_word(word) {
            self.pos += 1;
            return Ok(());
        }
        Err(self.error_here(&format!("odotin {word}")))
    }

    fn at_word(&self, word: &str) -> bool {
        self.word_at(self.pos) == Some(word)
    }

    fn word_at(&self, i: usize) -> Option<&str> {
        match self.tokens.get(i) {
            Some((Token::Word(w), _)) => Some(w.as_str()),
            _ => None,
        }
    }

    fn line(&self) -> usize {
        self.tokens
            .get(self.pos)
            .or_else(|| self.tokens.last())
            .map_or(1, |(_, line)| *line)
    }

    fn error_here(&self, message: &str) -> SpedeError {
        error(self.line(), message)
    }
}

fn check_names(statements: &[Statement], declarations: &[Declaration]) -> Result<(), SpedeError> {
    for statement in statements {
        match statement {
            Statement::Helvata { value, line } => {
                declared_type(value, declarations, *line)?;
            }
            Statement::VoeRahma { .. } => {}
            Statement::Nimittain {
                subject,
                arms,
                line,
            } => {
                if declared_type(subject, declarations, *line)? != ValueType::Number {
                    return Err(error(*line, "nimittain tarvii luvun"));
                }
                for arm in arms {
                    check_names(&arm.body, declarations)?;
                }
            }
        }
    }
    Ok(())
}

#[derive(PartialEq)]
enum ValueType {
    Number,
    Text,
}

fn declared_type(
    expression: &Expression,
    declarations: &[Declaration],
    line: usize,
) -> Result<ValueType, SpedeError> {
    match expression {
        Expression::Number(_) => Ok(ValueType::Number),
        Expression::Text(_) => Ok(ValueType::Text),
        Expression::Variable(name) => match declarations.iter().find(|d| d.name == *name) {
            Some(Declaration {
                value: Literal::Suottaapi(_),
                ..
            }) => Ok(ValueType::Number),
            Some(Declaration {
                value: Literal::Suattaapi(_),
                ..
            }) => Ok(ValueType::Text),
            None => Err(error(line, &format!("muuttujaa {name} ei oo määritelty"))),
        },
    }
}

enum Flow {
    Next,
    Break,
    Exit(i32),
}

enum Value {
    Number(i64),
    Text(String),
}

struct Machine<'a> {
    program: &'a Program,
    output: String,
}

impl Machine<'_> {
    fn statements(&mut self, statements: &[Statement]) -> Result<Flow, SpedeError> {
        for statement in statements {
            match self.statement(statement)? {
                Flow::Next => {}
                other => return Ok(other),
            }
        }
        Ok(Flow::Next)
    }

    fn statement(&mut self, statement: &Statement) -> Result<Flow, SpedeError> {
        match statement {
            Statement::Helvata { value, line } => {
                let text = match self.evaluate(value, *line)? {
                    Value::Number(n) => n.to_string(),
                    Value::Text(t) => t,
                };
                self.print(&text, *line)?;
                Ok(Flow::Break)
            }
            Statement::VoeRahma { line } => {
                self.print(VOE_RAHMA, *line)?;
                Ok(Flow::Exit(1))
            }
            Statement::Nimittain {
                subject,
                arms,
                line,
            } => {
                let Value::Number(subject) = self.evaluate(subject, *line)? else {
                    return Err(error(*line, "nimittain tarvii luvun"));
                };
                let start = arms
                    .iter()
                    .position(|a| a.label == Label::SuattaapiOllaEtta(subject))
                    .or_else(|| {
                        arms.iter()
                            .position(|a| a.label == Label::VuanSuattaapiOlla)
                    });
                let Some(start) = start else {
                    return Ok(Flow::Next);
                };
                for arm in &arms[start..] {
                    match self.statements(&arm.body)? {
                        Flow::Next => {}
                        Flow::Break => return Ok(Flow::Next),
                        exit => return Ok(exit),
                    }
                }
                Ok(Flow::Next)
            }
        }
    }

    fn evaluate(&self, expression: &Expression, line: usize) -> Result<Value, SpedeError> {
        match expression {
            Expression::Number(n) => Ok(Value::Number(*n)),
            Expression::Text(t) => Ok(Value::Text(t.clone())),
            Expression::Variable(name) => {
                match self.program.declarations.iter().find(|d| d.name == *name) {
                    Some(Declaration {
                        value: Literal::Suottaapi(n),
                        ..
                    }) => Ok(Value::Number(*n)),
                    Some(Declaration {
                        value: Literal::Suattaapi(t),
                        ..
                    }) => Ok(Value::Text(t.clone())),
                    None => Err(error(line, &format!("muuttujaa {name} ei oo määritelty"))),
                }
            }
        }
    }

    fn print(&mut self, text: &str, line: usize) -> Result<(), SpedeError> {
        if self.output.len() + text.len() + 1 > MAX_OUTPUT_BYTES {
            return Err(error(line, "ohjelma tulostaa liikaa"));
        }
        self.output.push_str(text);
        self.output.push('\n');
        Ok(())
    }
}

fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "suattaapi"
            | "suottaapi"
            | "olla"
            | "olla_vuan"
            | "nimittain"
            | "suattaapi_olla_etta"
            | "vuan_suattaapi_olla"
            | "helvata"
            | "eheheh"
            | "voe_rahma"
    )
}

#[cfg(kani)]
mod proofs {
    use super::*;

    const TEXTS: [&str; 2] = ["a", "b"];

    fn any_body() -> Vec<Statement> {
        match kani::any_where(|n: &u8| *n < 4) {
            0 => Vec::new(),
            1 => vec![Statement::VoeRahma { line: 1 }],
            choice => vec![Statement::Helvata {
                value: Expression::Text(TEXTS[(choice - 2) as usize].to_string()),
                line: 1,
            }],
        }
    }

    fn any_switch() -> (i64, Vec<Arm>) {
        let subject: i64 = kani::any_where(|n: &i64| (0..4).contains(n));
        let count: usize = kani::any_where(|n: &usize| *n <= 3);
        let default_at: usize = kani::any_where(|n: &usize| *n <= 3);
        let mut arms = Vec::with_capacity(count);
        for index in 0..count {
            let label = if index == default_at {
                Label::VuanSuattaapiOlla
            } else {
                let value: i64 = kani::any_where(|n: &i64| (0..4).contains(n));
                kani::assume(
                    !arms
                        .iter()
                        .any(|a: &Arm| a.label == Label::SuattaapiOllaEtta(value)),
                );
                Label::SuattaapiOllaEtta(value)
            };
            arms.push(Arm {
                label,
                body: any_body(),
            });
        }
        (subject, arms)
    }

    fn run(subject: i64, arms: &[Arm]) -> (String, i32) {
        let program = Program {
            declarations: Vec::new(),
            main: vec![Statement::Nimittain {
                subject: Expression::Number(subject),
                arms: arms.to_vec(),
                line: 1,
            }],
        };
        let mut machine = Machine {
            program: &program,
            output: String::new(),
        };
        let exit = match machine
            .statements(&program.main)
            .expect("small programs run")
        {
            Flow::Exit(code) => code,
            Flow::Next | Flow::Break => 0,
        };
        (machine.output, exit)
    }

    #[kani::proof]
    #[kani::unwind(6)]
    fn nimittain_follows_cpp_switch_semantics() {
        let (subject, arms) = any_switch();
        let (output, exit) = run(subject, &arms);
        assert!(exit == 0 || exit == 1);
        let start = arms
            .iter()
            .position(|a| a.label == Label::SuattaapiOllaEtta(subject))
            .or_else(|| {
                arms.iter()
                    .position(|a| a.label == Label::VuanSuattaapiOlla)
            });
        let Some(start) = start else {
            assert!(output.is_empty() && exit == 0);
            return;
        };
        let first = arms[start..].iter().find_map(|a| a.body.first());
        match first {
            None => assert!(output.is_empty() && exit == 0),
            Some(Statement::VoeRahma { .. }) => {
                assert_eq!(output, "Voe rähmä\n");
                assert_eq!(exit, 1);
            }
            Some(Statement::Helvata {
                value: Expression::Text(text),
                ..
            }) => {
                let mut expected = text.clone();
                expected.push('\n');
                assert_eq!(output, expected);
                assert_eq!(exit, 0);
            }
            Some(_) => unreachable!(),
        }
    }
}
