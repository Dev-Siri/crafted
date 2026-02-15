use anyhow::{Result, bail};

use crate::{
    expr::{
        AssignExpr, BinaryExpr, Expr, GroupingExpr, LiteralExpr, UnaryExpr, Value, VariableExpr,
    },
    stmt::{EnvironmentScope, ExprStmt, PrintStmt, Program, Stmt, VarStmt},
    token::{Token, TokenType},
};

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, current: 0 }
    }

    pub fn parse(&mut self) -> Result<Program> {
        let mut statements: Vec<Stmt> = vec![];

        while !self.is_end() {
            let stmt = self.declaration()?;
            statements.push(stmt);
        }

        Ok(Program {
            root: EnvironmentScope::new(),
            statements,
        })
    }
}

trait Parse {
    fn assignment(&mut self) -> Result<Expr>;
    fn variable_declaration(&mut self) -> Result<Stmt>;
    fn declaration(&mut self) -> Result<Stmt>;
    fn expression_statement(&mut self) -> Result<Stmt>;
    fn print_statement(&mut self) -> Result<Stmt>;
    fn statement(&mut self) -> Result<Stmt>;
    fn consume_expect(&mut self, token_type: TokenType, message: &str) -> Result<Token>;
    fn primary(&mut self) -> Result<Expr>;
    fn unary(&mut self) -> Result<Expr>;
    fn factor(&mut self) -> Result<Expr>;
    fn term(&mut self) -> Result<Expr>;
    fn comparison(&mut self) -> Result<Expr>;
    fn consume(&mut self) -> Token;
    fn is_end(&self) -> bool;
    fn previous(&self) -> Token;
    fn peek(&self) -> Token;
    fn check(&self, token_type: TokenType) -> bool;
    fn equality(&mut self) -> Result<Expr>;
    fn match_types(&mut self, token_types: &[TokenType]) -> bool;
    fn expression(&mut self) -> Result<Expr>;
}

impl Parse for Parser {
    fn expression(&mut self) -> Result<Expr> {
        self.assignment()
    }

    fn equality(&mut self) -> Result<Expr> {
        let mut expr = self.comparison()?;

        while self.match_types(&[TokenType::BangEqual, TokenType::EqualEqual]) {
            let operator = self.previous();
            let right = self.comparison()?;
            expr = Expr::Binary(BinaryExpr {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            })
        }

        Ok(expr)
    }

    fn match_types(&mut self, token_types: &[TokenType]) -> bool {
        for token_type in token_types {
            if self.check(*token_type) {
                self.consume();
                return true;
            }
        }

        false
    }

    fn check(&self, token_type: TokenType) -> bool {
        if self.is_end() {
            return false;
        }

        self.peek().token_type == token_type
    }

    fn consume(&mut self) -> Token {
        if !self.is_end() {
            self.current += 1;
        }

        self.previous()
    }

    fn consume_expect(&mut self, token_type: TokenType, message: &str) -> Result<Token> {
        if self.check(token_type) {
            return Ok(self.consume());
        }

        if token_type == TokenType::Eof {
            bail!("Parse Error: {} at end.", message);
        }

        bail!("Parse Error: {} at token {}.", message, self.current);
    }

    fn is_end(&self) -> bool {
        self.peek().token_type == TokenType::Eof
    }

    fn peek(&self) -> Token {
        self.tokens.get(self.current).cloned().unwrap_or(Token {
            token_type: TokenType::Eof,
            line: self.current,
            text: "".to_string(),
            literal: None,
        })
    }

    fn previous(&self) -> Token {
        self.tokens.get(self.current - 1).cloned().unwrap_or(Token {
            token_type: TokenType::Eof,
            line: self.current,
            text: "".to_string(),
            literal: None,
        })
    }

    fn comparison(&mut self) -> Result<Expr> {
        let mut expr = self.term()?;

        while self.match_types(&[
            TokenType::Greater,
            TokenType::GreaterEqual,
            TokenType::Less,
            TokenType::LessEqual,
        ]) {
            let operator = self.previous();
            let right = self.term()?;
            expr = Expr::Binary(BinaryExpr {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            });
        }

        Ok(expr)
    }

    fn term(&mut self) -> Result<Expr> {
        let mut expr = self.factor()?;

        while self.match_types(&[TokenType::Minus, TokenType::Plus]) {
            let operator = self.previous();
            let right = self.factor()?;

            expr = Expr::Binary(BinaryExpr {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            });
        }

        Ok(expr)
    }

    fn factor(&mut self) -> Result<Expr> {
        let mut expr = self.unary()?;

        while self.match_types(&[TokenType::Asterisk, TokenType::Slash]) {
            let operator = self.previous();
            let right = self.unary()?;

            expr = Expr::Binary(BinaryExpr {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            });
        }

        Ok(expr)
    }

    fn unary(&mut self) -> Result<Expr> {
        while self.match_types(&[TokenType::Bang, TokenType::Minus]) {
            let operator = self.previous();
            let right = self.unary()?;

            return Ok(Expr::Unary(UnaryExpr {
                operator,
                right: Box::new(right),
            }));
        }

        self.primary()
    }

    fn primary(&mut self) -> Result<Expr> {
        if self.match_types(&[TokenType::False]) {
            return Ok(Expr::Literal(LiteralExpr {
                value: Value::Bool(false),
            }));
        }
        if self.match_types(&[TokenType::True]) {
            return Ok(Expr::Literal(LiteralExpr {
                value: Value::Bool(true),
            }));
        }

        if self.match_types(&[TokenType::Nil]) {
            return Ok(Expr::Literal(LiteralExpr { value: Value::Nil }));
        }

        if self.match_types(&[TokenType::String, TokenType::Number]) {
            if let Some(value) = self.previous().literal {
                return Ok(Expr::Literal(LiteralExpr { value }));
            }
        }

        if self.match_types(&[TokenType::Identifier]) {
            return Ok(Expr::Variable(VariableExpr {
                name: self.previous(),
            }));
        }

        if self.match_types(&[TokenType::LeftParen]) {
            let expr = self.expression()?;
            self.consume_expect(TokenType::RightParen, "Expected ')' after expression")?;
            return Ok(Expr::Grouping(GroupingExpr {
                expression: Box::new(expr),
            }));
        }

        bail!("Expected expression at line {}.", self.peek().line)
    }

    fn statement(&mut self) -> Result<Stmt> {
        if self.match_types(&[TokenType::Print]) {
            return self.print_statement();
        }

        self.expression_statement()
    }

    fn print_statement(&mut self) -> Result<Stmt> {
        let value = self.expression()?;
        self.consume_expect(TokenType::Semicolon, "Expected ';' after print.")?;
        Ok(Stmt::Print(PrintStmt { expression: value }))
    }

    fn expression_statement(&mut self) -> Result<Stmt> {
        let expr = self.expression()?;
        self.consume_expect(TokenType::Semicolon, "Expected ';' after expression.")?;
        Ok(Stmt::Expression(ExprStmt { expression: expr }))
    }

    fn declaration(&mut self) -> Result<Stmt> {
        if self.match_types(&[TokenType::Var]) {
            return self.variable_declaration();
        }

        self.statement()
    }

    fn variable_declaration(&mut self) -> Result<Stmt> {
        let name = self.consume_expect(TokenType::Identifier, "Expected variable name.")?;

        let mut initializer = None;
        if self.match_types(&[TokenType::Equal]) {
            initializer = Some(self.expression()?);
        }

        self.consume_expect(
            TokenType::Semicolon,
            "Expected ';' after variable declaration.",
        )?;

        Ok(Stmt::Var(VarStmt { name, initializer }))
    }

    fn assignment(&mut self) -> Result<Expr> {
        let expr = self.equality()?;

        if self.match_types(&[TokenType::Equal]) {
            let equals = self.previous();
            let value = self.assignment()?;

            if let Expr::Variable(var) = expr {
                return Ok(Expr::Assignment(AssignExpr {
                    name: var.name,
                    value: Box::new(value),
                }));
            }

            bail!("Invalid assignment target at line {}.", equals.line);
        }

        Ok(expr)
    }
}
