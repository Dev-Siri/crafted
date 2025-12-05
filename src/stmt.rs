use std::collections::HashMap;

use anyhow::{Result, bail};
use colored::Colorize;

use crate::{
    expr::{Expr, Value},
    token::Token,
};

#[derive(Debug, Clone)]
pub struct Program {
    pub root: EnvironmentScope,
    pub statements: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub struct EnvironmentScope {
    pub scope: HashMap<String, Value>,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Expression(ExprStmt),
    Print(PrintStmt),
    Var(VarStmt),
}

#[derive(Debug, Clone)]
pub struct ExprStmt {
    pub expression: Expr,
}

#[derive(Debug, Clone)]
pub struct PrintStmt {
    pub expression: Expr,
}

#[derive(Debug, Clone)]
pub struct VarStmt {
    pub name: Token,
    pub initializer: Option<Expr>,
}

impl Stmt {
    pub fn eval(&self, scope: &mut EnvironmentScope) -> Result<()> {
        match self {
            Self::Expression(expr_stmt) => {
                expr_stmt.expression.eval(scope)?;
            }
            Self::Var(var_stmt) => {
                let value = if let Some(init_expr) = &var_stmt.initializer {
                    init_expr.eval(scope)?
                } else {
                    Value::Nil
                };

                scope.set(var_stmt.name.text.clone(), value);
            }
            Self::Print(print_stmt) => match print_stmt.expression.eval(scope)? {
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
    pub fn run(&mut self) -> Result<()> {
        Ok(for stmt in &self.statements {
            stmt.eval(&mut self.root)?;
        })
    }
}

impl EnvironmentScope {
    pub fn new() -> Self {
        Self {
            scope: HashMap::new(),
        }
    }

    pub fn get(&self, name: &String) -> Result<&Value> {
        match self.scope.get(name) {
            Some(var) => Ok(var),
            None => bail!("Undefined variable '{}'.", name),
        }
    }

    #[inline]
    pub fn set(&mut self, name: String, value: Value) {
        self.scope.insert(name, value);
    }
}
