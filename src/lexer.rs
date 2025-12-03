use anyhow::Result;

use crate::token::TokenType;

pub struct Lexer;

impl Lexer {
    pub fn scan(source: String) -> Result<Vec<TokenType>> {
        Ok(vec![])
    }
}

trait Lex {}

impl Lex for Lexer {}
