use anyhow::{Result, bail};

use crate::token::{Literal, Token, TokenType};

pub struct Lexer {
    source: String,
    tokens: Vec<Token>,
    start: usize,
    current: usize,
    line: u32,
}

impl Lexer {
    pub fn new(source: String) -> Self {
        Self {
            source,
            tokens: vec![],
            start: 0,
            current: 0,
            line: 1,
        }
    }

    pub fn scan(&mut self) -> Result<&Vec<Token>> {
        while !self.is_end() {
            self.start = self.current;
            self.scan_token()?;
        }

        self.tokens.push(Token {
            token_type: TokenType::Eof,
            text: "".to_string(),
            line: self.line,
            literal: None,
        });
        Ok(&self.tokens)
    }
}

trait Lex {
    fn is_end(&self) -> bool;
    fn consume(&mut self) -> Option<char>;
    fn add_token(&mut self, token_type: TokenType, literal: Option<Literal>);
    fn scan_token(&mut self) -> Result<()>;
}

impl Lex for Lexer {
    fn is_end(&self) -> bool {
        self.current >= self.source.len()
    }

    fn consume(&mut self) -> Option<char> {
        self.current += 1;
        self.source.chars().nth(self.current - 1)
    }

    fn add_token(&mut self, token_type: TokenType, literal: Option<Literal>) {
        let text = self.source[self.start..self.current].to_owned();
        self.tokens.push(Token {
            token_type,
            line: self.line,
            text,
            literal,
        });
    }

    fn scan_token(&mut self) -> Result<()> {
        let Some(c) = self.consume() else {
            return Ok(());
        };

        match c {
            '(' => self.add_token(TokenType::LeftParen, None),
            ')' => self.add_token(TokenType::RightParen, None),
            '{' => self.add_token(TokenType::LeftBrace, None),
            '}' => self.add_token(TokenType::RightBrace, None),
            ',' => self.add_token(TokenType::Comma, None),
            '.' => self.add_token(TokenType::Dot, None),
            '-' => self.add_token(TokenType::Minus, None),
            '+' => self.add_token(TokenType::Plus, None),
            ';' => self.add_token(TokenType::Semicolon, None),
            '*' => self.add_token(TokenType::Star, None),
            _ => bail!("Unexpected character at line {}", self.line),
        }

        Ok(())
    }
}
