use anyhow::{Result, bail};

use crate::{
    expr::Value,
    token::{Token, TokenType, match_identifier_to_keywords},
};

pub struct Lexer {
    source: String,
    start: usize,
    current: usize,
    line: usize,
}

impl Lexer {
    pub fn new(source: String) -> Self {
        Self {
            source,
            start: 0,
            current: 0,
            line: 1,
        }
    }

    pub fn scan(&mut self) -> Result<Vec<Token>> {
        let mut tokens: Vec<Token> = vec![];
        while !self.is_end() {
            self.start = self.current;

            if let Some(token) = self.scan_token()? {
                tokens.push(token);
            }
        }

        tokens.push(Token {
            token_type: TokenType::Eof,
            text: "".to_string(),
            line: self.line,
            literal: None,
        });
        Ok(tokens)
    }
}

trait Lex {
    fn lex_identifier(&mut self) -> Result<Token>;
    fn peek_next(&self) -> char;
    fn lex_number(&mut self) -> Result<Token>;
    fn lex_string(&mut self) -> Result<Token>;
    fn is_end(&self) -> bool;
    fn consume(&mut self) -> char;
    fn create_token(&self, token_type: TokenType, literal: Option<Value>) -> Token;
    fn scan_token(&mut self) -> Result<Option<Token>>;
    fn match_char(&mut self, expected: char) -> bool;
    fn peek(&self) -> char;
}

impl Lex for Lexer {
    fn is_end(&self) -> bool {
        self.current >= self.source.len()
    }

    fn consume(&mut self) -> char {
        self.current += 1;
        self.source.chars().nth(self.current - 1).unwrap_or('\0')
    }

    fn create_token(&self, token_type: TokenType, literal: Option<Value>) -> Token {
        let text = self.source[self.start..self.current].to_owned();
        Token {
            token_type,
            line: self.line,
            text,
            literal,
        }
    }

    fn scan_token(&mut self) -> Result<Option<Token>> {
        let c = self.consume();

        Ok(match c {
            ' ' | '\r' | '\t' => None,
            '\n' => {
                self.current += 1;
                None
            }
            '(' => Some(self.create_token(TokenType::LeftParen, None)),
            ')' => Some(self.create_token(TokenType::RightParen, None)),
            '{' => Some(self.create_token(TokenType::LeftBrace, None)),
            '}' => Some(self.create_token(TokenType::RightBrace, None)),
            ',' => Some(self.create_token(TokenType::Comma, None)),
            '.' => Some(self.create_token(TokenType::Dot, None)),
            '-' => Some(self.create_token(TokenType::Minus, None)),
            '+' => Some(self.create_token(TokenType::Plus, None)),
            ';' => Some(self.create_token(TokenType::Semicolon, None)),
            '*' => Some(self.create_token(TokenType::Asterisk, None)),
            '!' => {
                let token_type = if self.match_char('=') {
                    TokenType::BangEqual
                } else {
                    TokenType::Bang
                };

                Some(self.create_token(token_type, None))
            }
            '=' => {
                let token_type = if self.match_char('=') {
                    TokenType::EqualEqual
                } else {
                    TokenType::Equal
                };

                Some(self.create_token(token_type, None))
            }
            '<' => {
                let token_type = if self.match_char('=') {
                    TokenType::LessEqual
                } else {
                    TokenType::Less
                };

                Some(self.create_token(token_type, None))
            }
            '>' => {
                let token_type = if self.match_char('=') {
                    TokenType::GreaterEqual
                } else {
                    TokenType::Greater
                };

                Some(self.create_token(token_type, None))
            }
            '/' => {
                if self.match_char('/') {
                    while self.peek() != '\n' && !self.is_end() {
                        self.consume();
                    }
                    return Ok(None);
                } else {
                    Some(self.create_token(TokenType::Slash, None))
                }
            }
            '"' => Some(self.lex_string()?),
            ch => {
                if ch.is_numeric() {
                    return Ok(Some(self.lex_number()?));
                } else if ch.is_alphabetic() {
                    return Ok(Some(self.lex_identifier()?));
                }

                bail!("Unexpected character at line {}", self.line)
            }
        })
    }

    fn match_char(&mut self, expected: char) -> bool {
        if self.is_end() {
            return false;
        }

        if self.source.chars().nth(self.current) != Some(expected) {
            return false;
        }

        self.current += 1;
        true
    }

    fn peek(&self) -> char {
        if self.is_end() {
            return '\0';
        }

        self.source.chars().nth(self.current).unwrap_or('\0')
    }

    fn peek_next(&self) -> char {
        if self.current + 1 >= self.source.len() {
            return '\0';
        }

        self.source.chars().nth(self.current + 1).unwrap_or('\0')
    }

    fn lex_string(&mut self) -> Result<Token> {
        while self.peek() != '"' && !self.is_end() {
            if self.peek() == '\n' {
                self.line += 1;
            }
            self.consume();
        }

        if self.is_end() {
            bail!("Unterminated string at line {}", self.line);
        }

        // The closing " of the string.
        self.consume();
        let literal_value = &self.source[self.start - 1..self.current - 1];
        Ok(self.create_token(
            TokenType::String,
            Some(Value::String(literal_value.to_owned())),
        ))
    }

    fn lex_number(&mut self) -> Result<Token> {
        while self.peek().is_numeric() && !self.is_end() {
            self.consume();
        }

        if self.peek() == '.' && self.peek_next().is_numeric() {
            self.consume();

            while self.peek().is_numeric() {
                self.consume();
            }
        }

        let literal_value = self.source[self.start..self.current].trim().to_owned();

        Ok(self.create_token(
            TokenType::Number,
            Some(Value::Number(literal_value.parse()?)),
        ))
    }

    fn lex_identifier(&mut self) -> Result<Token> {
        while self.peek().is_alphanumeric() {
            self.consume();
        }

        let literal_value = self.source[self.start..self.current].trim();
        let token_type =
            match_identifier_to_keywords(literal_value).unwrap_or(TokenType::Identifier);

        Ok(self.create_token(token_type, None))
    }
}
