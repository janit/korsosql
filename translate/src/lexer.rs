use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

use crate::Error;

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Word,
    QuotedName,
    Text,
    Number,
    Parameter,
    Symbol,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: Kind,
    pub text: String,
    pub key: String,
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub column: usize,
}

pub fn tokenize(source: &str) -> Result<Vec<Token>, Error> {
    let mut lexer = Lexer {
        source,
        chars: source.char_indices().collect(),
        index: 0,
        line: 1,
        column: 1,
        tokens: Vec::new(),
    };
    lexer.run()?;
    Ok(lexer.tokens)
}

struct Lexer<'a> {
    source: &'a str,
    chars: Vec<(usize, char)>,
    index: usize,
    line: usize,
    column: usize,
    tokens: Vec<Token>,
}

const SYMBOLS: [&str; 26] = [
    "->>", "->", "<=", ">=", "<>", "!=", "==", "||", "<<", ">>", "(", ")", ",", ";", ".", "+", "-",
    "*", "/", "%", "<", ">", "=", "&", "|", "~",
];

impl Lexer<'_> {
    fn run(&mut self) -> Result<(), Error> {
        while let Some(c) = self.peek(0) {
            if c.is_whitespace() {
                self.advance();
            } else if c == '-' && self.peek(1) == Some('-') {
                self.skip_line_comment();
            } else if c == '/' && self.peek(1) == Some('*') {
                self.skip_block_comment()?;
            } else if c == '\'' {
                self.quoted(Kind::Text, '\'', "a string")?;
            } else if c == '"' {
                self.quoted(Kind::QuotedName, '"', "a quoted name")?;
            } else if c.is_ascii_digit()
                || (c == '.' && self.peek(1).is_some_and(|n| n.is_ascii_digit()))
            {
                self.number();
            } else if c.is_alphabetic() || c == '_' {
                self.word();
            } else if matches!(c, '?' | ':' | '@' | '$') {
                self.parameter()?;
            } else {
                self.symbol()?;
            }
        }
        Ok(())
    }

    fn peek(&self, ahead: usize) -> Option<char> {
        self.chars.get(self.index + ahead).map(|(_, c)| *c)
    }

    fn offset(&self) -> usize {
        self.chars
            .get(self.index)
            .map_or(self.source.len(), |(o, _)| *o)
    }

    fn advance(&mut self) {
        if let Some((_, c)) = self.chars.get(self.index) {
            if *c == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
            self.index += 1;
        }
    }

    fn skip_line_comment(&mut self) {
        while let Some(c) = self.peek(0) {
            if c == '\n' {
                break;
            }
            self.advance();
        }
    }

    fn skip_block_comment(&mut self) -> Result<(), Error> {
        let (line, column) = (self.line, self.column);
        self.advance();
        self.advance();
        loop {
            match self.peek(0) {
                None => {
                    return Err(Error::at(
                        line,
                        column,
                        "comment /* is never closed with */",
                    ))
                }
                Some('*') if self.peek(1) == Some('/') => {
                    self.advance();
                    self.advance();
                    return Ok(());
                }
                Some(_) => self.advance(),
            }
        }
    }

    fn quoted(&mut self, kind: Kind, quote: char, what: &str) -> Result<(), Error> {
        let (start, line, column) = (self.offset(), self.line, self.column);
        self.advance();
        let mut value = String::new();
        loop {
            match self.peek(0) {
                None => {
                    return Err(Error::at(
                        line,
                        column,
                        &format!("{what} is never closed with {quote}"),
                    ))
                }
                Some(c) if c == quote && self.peek(1) == Some(quote) => {
                    value.push(quote);
                    self.advance();
                    self.advance();
                }
                Some(c) if c == quote => {
                    self.advance();
                    break;
                }
                Some(c) => {
                    value.push(c);
                    self.advance();
                }
            }
        }
        let end = self.offset();
        let text = self.source[start..end].to_string();
        let key = if kind == Kind::QuotedName {
            value
        } else {
            String::new()
        };
        self.push(kind, text, key, start, end, line, column);
        Ok(())
    }

    fn number(&mut self) {
        let (start, line, column) = (self.offset(), self.line, self.column);
        while self.peek(0).is_some_and(|c| c.is_ascii_digit()) {
            self.advance();
        }
        if self.peek(0) == Some('.')
            && (self.peek(1).is_some_and(|c| c.is_ascii_digit()) || start == self.offset())
        {
            self.advance();
        }
        while self.peek(0).is_some_and(|c| c.is_ascii_digit()) {
            self.advance();
        }
        if matches!(self.peek(0), Some('e' | 'E'))
            && (self.peek(1).is_some_and(|c| c.is_ascii_digit())
                || (matches!(self.peek(1), Some('+' | '-'))
                    && self.peek(2).is_some_and(|c| c.is_ascii_digit())))
        {
            self.advance();
            self.advance();
            while self.peek(0).is_some_and(|c| c.is_ascii_digit()) {
                self.advance();
            }
        }
        let end = self.offset();
        let text = self.source[start..end].to_string();
        self.push(Kind::Number, text, String::new(), start, end, line, column);
    }

    fn word(&mut self) {
        let (start, line, column) = (self.offset(), self.line, self.column);
        while self
            .peek(0)
            .is_some_and(|c| c.is_alphanumeric() || c == '_' || is_combining_mark(c))
        {
            self.advance();
        }
        let end = self.offset();
        let text: String = self.source[start..end].nfc().collect();
        let key = keyword_key(&text);
        self.push(Kind::Word, text, key, start, end, line, column);
    }

    fn parameter(&mut self) -> Result<(), Error> {
        let (start, line, column) = (self.offset(), self.line, self.column);
        let first = self.peek(0).unwrap_or('?');
        self.advance();
        let belongs = |c: char| {
            if first == '?' {
                c.is_ascii_digit()
            } else {
                c.is_alphanumeric() || c == '_'
            }
        };
        while self.peek(0).is_some_and(belongs) {
            self.advance();
        }
        let end = self.offset();
        if first != '?' && end - start == 1 {
            return Err(Error::at(
                line,
                column,
                &format!("parameter {first} needs a name"),
            ));
        }
        let text = self.source[start..end].to_string();
        self.push(
            Kind::Parameter,
            text,
            String::new(),
            start,
            end,
            line,
            column,
        );
        Ok(())
    }

    fn symbol(&mut self) -> Result<(), Error> {
        let (start, line, column) = (self.offset(), self.line, self.column);
        let rest = &self.source[start..];
        let Some(symbol) = SYMBOLS.iter().find(|s| rest.starts_with(**s)) else {
            let c = self.peek(0).unwrap_or(' ');
            return Err(Error::at(
                line,
                column,
                &format!("unexpected character {c}"),
            ));
        };
        for _ in symbol.chars() {
            self.advance();
        }
        let end = self.offset();
        self.push(
            Kind::Symbol,
            symbol.to_string(),
            symbol.to_string(),
            start,
            end,
            line,
            column,
        );
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn push(
        &mut self,
        kind: Kind,
        text: String,
        key: String,
        start: usize,
        end: usize,
        line: usize,
        column: usize,
    ) {
        self.tokens.push(Token {
            kind,
            text,
            key,
            start,
            end,
            line,
            column,
        });
    }
}

fn keyword_key(word: &str) -> String {
    let upper = word.to_uppercase();
    match upper.as_str() {
        "NIINKO" | "NIINKUN" => "NIINKU".to_string(),
        "TOTANOI" => "TOTANOIN".to_string(),
        "TOHON" => "TOHO".to_string(),
        "TÄHÄN" => "TÄHÄ".to_string(),
        "SAATANASTI" => "SAATANAST".to_string(),
        _ => upper,
    }
}

pub fn name_key(word: &str) -> String {
    word.nfc().collect::<String>().to_lowercase()
}
