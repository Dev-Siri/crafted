use anyhow::{Result, bail};

use crate::token::{Literal, Token, TokenType};

pub struct Lexer {
    source: String,
    start: usize,
    current: usize,
    line: u32,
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
    fn is_end(&self) -> bool;
    fn consume(&mut self) -> Option<char>;
    fn create_token(&self, token_type: TokenType, literal: Option<Literal>) -> Token;
    fn scan_token(&mut self) -> Result<Option<Token>>;
    fn match_char(&mut self, expected: char) -> bool;
    fn peek(&self) -> char;
}

impl Lex for Lexer {
    fn is_end(&self) -> bool {
        self.current >= self.source.len()
    }

    fn consume(&mut self) -> Option<char> {
        self.current += 1;
        self.source.chars().nth(self.current - 1)
    }

    fn create_token(&self, token_type: TokenType, literal: Option<Literal>) -> Token {
        let text = self.source[self.start..self.current].to_owned();
        Token {
            token_type,
            line: self.line,
            text,
            literal,
        }
    }

    fn scan_token(&mut self) -> Result<Option<Token>> {
        let Some(c) = self.consume() else {
            return Ok(None);
        };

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
            '*' => Some(self.create_token(TokenType::Star, None)),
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
            _ => bail!("Unexpected character at line {}", self.line),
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
}
