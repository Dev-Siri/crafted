use anyhow::{Result, bail};

use crate::token::{Token, TokenType};

#[derive(Debug, Clone)]
pub enum Expr {
    Binary(BinaryExpr),
    Grouping(GroupingExpr),
    Literal(LiteralExpr),
    Unary(UnaryExpr),
}

#[derive(Debug, Clone)]
pub struct BinaryExpr {
    pub left: Box<Expr>,
    pub operator: Token,
    pub right: Box<Expr>,
}

#[derive(Debug, Clone)]
pub struct GroupingExpr {
    pub expression: Box<Expr>,
}

#[derive(Debug, Clone)]
pub struct LiteralExpr {
    pub value: Value,
}

#[derive(Debug, Clone)]
pub struct UnaryExpr {
    pub operator: Token,
    pub right: Box<Expr>,
}

#[derive(Debug, Clone)]
pub enum Value {
    String(String),
    Number(f64),
    Bool(bool),
    Nil,
}

impl Expr {
    fn eval(&self) -> Result<Value> {
        Ok(match self {
            Expr::Literal(v) => v.value.clone(),
            Expr::Unary(u) => match u.operator.token_type {
                TokenType::Minus => match u.right.eval()? {
                    Value::Number(number) => Value::Number(-number),
                    _ => bail!("Type Error: Cannot negate a string."),
                },
                _ => bail!("Invalid unary operator."),
            },
            Expr::Binary(b) => match b.operator.token_type {
                TokenType::Minus => {
                    let right = match b.right.eval()? {
                        Value::Number(number) => number,
                        _ => bail!("Type Error: Cannot subtract a string."),
                    };
                    let left = match b.left.eval()? {
                        Value::Number(number) => number,
                        _ => bail!("Type Error: Cannot subtract a string."),
                    };

                    Value::Number(left - right)
                }
                _ => bail!("Invalid binary operator."),
            },
            Expr::Grouping(g) => g.expression.eval()?,
        })
    }
}
