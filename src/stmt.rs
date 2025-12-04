use anyhow::Result;
use colored::Colorize;

use crate::expr::{Expr, Value};

#[derive(Debug, Clone)]
pub struct Program {
    pub statements: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Expression(ExprStmt),
    Print(PrintStmt),
}

#[derive(Debug, Clone)]
pub struct ExprStmt {
    pub expression: Expr,
}

#[derive(Debug, Clone)]
pub struct PrintStmt {
    pub expression: Expr,
}

impl Stmt {
    pub fn eval(&self) -> Result<()> {
        match self {
            Stmt::Expression(expr_stmt) => {
                expr_stmt.expression.eval()?;
            }
            Stmt::Print(print_stmt) => match print_stmt.expression.eval()? {
                Value::Bool(boolean) => println!("{}", boolean.to_string().yellow()),
                Value::Number(number) => println!("{}", number.to_string().blue()),
                Value::String(string) => println!("{}", string.green()),
                Value::Nil => println!("{}", "nil".bright_black()),
            },
        }

        Ok(())
    }
}

impl Program {
    pub fn run(&self) -> Result<()> {
        Ok(for stmt in &self.statements {
            stmt.eval()?;
        })
    }
}
