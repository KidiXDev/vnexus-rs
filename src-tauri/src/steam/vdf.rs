use std::{iter::Peekable, str::Chars};

#[derive(Debug, PartialEq)]
pub enum Value {
    Text(String),
    Map(Vec<(String, Value)>),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.entries()
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(key))
            .map(|(_, value)| value)
    }

    pub fn text(&self, key: &str) -> Option<&str> {
        match self.get(key)? {
            Value::Text(text) => Some(text),
            Value::Map(_) => None,
        }
    }

    pub fn as_text(&self) -> Option<&str> {
        match self {
            Value::Text(text) => Some(text),
            Value::Map(_) => None,
        }
    }

    pub fn entries(&self) -> &[(String, Value)] {
        match self {
            Value::Map(entries) => entries,
            Value::Text(_) => &[],
        }
    }
}

pub fn parse(input: &str) -> Option<Value> {
    parse_map(&mut Tokens(input.chars().peekable()), false).map(Value::Map)
}

fn parse_map(tokens: &mut Tokens<'_>, nested: bool) -> Option<Vec<(String, Value)>> {
    let mut entries = Vec::new();
    loop {
        match tokens.next() {
            None => return (!nested).then_some(entries),
            Some(Token::Close) => return nested.then_some(entries),
            Some(Token::Open) => return None,
            Some(Token::Text(key)) => {
                let value = match tokens.next()? {
                    Token::Text(text) => Value::Text(text),
                    Token::Open => Value::Map(parse_map(tokens, true)?),
                    Token::Close => return None,
                };
                entries.push((key, value));
            }
        }
    }
}

enum Token {
    Open,
    Close,
    Text(String),
}

struct Tokens<'a>(Peekable<Chars<'a>>);

impl Tokens<'_> {
    fn skip_until(&mut self, end: char) {
        for c in self.0.by_ref() {
            if c == end {
                break;
            }
        }
    }

    fn quoted(&mut self) -> String {
        let mut text = String::new();
        while let Some(c) = self.0.next() {
            match c {
                '"' => break,
                '\\' => match self.0.next() {
                    Some('n') => text.push('\n'),
                    Some('t') => text.push('\t'),
                    Some(other) => text.push(other),
                    None => break,
                },
                c => text.push(c),
            }
        }
        text
    }

    fn bare(&mut self, first: char) -> String {
        let mut text = String::from(first);
        while let Some(&c) = self.0.peek() {
            if c.is_whitespace() || matches!(c, '{' | '}' | '"') {
                break;
            }
            text.push(c);
            self.0.next();
        }
        text
    }
}

impl Iterator for Tokens<'_> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        loop {
            match self.0.next()? {
                c if c.is_whitespace() => {}
                '/' if self.0.peek() == Some(&'/') => self.skip_until('\n'),
                '[' => self.skip_until(']'),
                '{' => return Some(Token::Open),
                '}' => return Some(Token::Close),
                '"' => return Some(Token::Text(self.quoted())),
                c => return Some(Token::Text(self.bare(c))),
            }
        }
    }
}
