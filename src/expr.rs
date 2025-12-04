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

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    String(String),
    Number(f64),
    Bool(bool),
    Nil,
}

impl Value {
    fn as_str(&self) -> &str {
        match self {
            Self::Bool(_) => "boolean",
            Self::Number(_) => "number",
            Self::String(_) => "string",
            Self::Nil => "nil",
        }
    }
}

impl Expr {
    pub fn eval(&self) -> Result<Value> {
        Ok(match self {
            Expr::Literal(v) => v.value.clone(),
            Expr::Unary(u) => match u.operator.token_type {
                TokenType::Minus => match u.right.eval()? {
                    Value::Number(number) => Value::Number(-number),
                    val => bail!("Type Error: Cannot negate a {}.", val.as_str()),
                },
                TokenType::Bang => match u.right.eval()? {
                    Value::Bool(boolean) => Value::Bool(!boolean),
                    Value::Nil => Value::Bool(false),
                    val => bail!("Type Error: Cannot flip a {}.", val.as_str()),
                },
                _ => bail!("Invalid unary operator."),
            },
            Expr::Binary(b) => match b.operator.token_type {
                TokenType::Minus => {
                    let right = match b.right.eval()? {
                        Value::Number(number) => number,
                        val => bail!("Type Error: Cannot subtract a {}.", val.as_str()),
                    };
                    let left = match b.left.eval()? {
                        Value::Number(number) => number,
                        val => bail!("Type Error: Cannot subtract a {}.", val.as_str()),
                    };

                    Value::Number(left - right)
                }
                TokenType::Plus => {
                    let evaled_values = (b.right.eval()?, b.left.eval()?);

                    if let (Value::String(right_str), Value::String(left_str)) = evaled_values {
                        return Ok(Value::String(format!("{}{}", left_str, right_str)));
                    }

                    if let (Value::Number(right_f64), Value::Number(left_f64)) = evaled_values {
                        return Ok(Value::Number(left_f64 + right_f64));
                    }

                    bail!(
                        "Type Error: Cannot add {} to {}.",
                        evaled_values.0.as_str(),
                        evaled_values.1.as_str()
                    )
                }
                TokenType::Asterisk => {
                    let right = match b.right.eval()? {
                        Value::Number(number) => number,
                        val => bail!("Type Error: Cannot multiply a {}.", val.as_str()),
                    };
                    let left = match b.left.eval()? {
                        Value::Number(number) => number,
                        val => bail!("Type Error: Cannot multiply a {}.", val.as_str()),
                    };

                    Value::Number(left * right)
                }
                TokenType::Slash => {
                    let right = match b.right.eval()? {
                        Value::Number(number) => number,
                        val => bail!("Type Error: Cannot multiply a {}.", val.as_str()),
                    };
                    let left = match b.left.eval()? {
                        Value::Number(number) => number,
                        val => bail!("Type Error: Cannot multiply a {}.", val.as_str()),
                    };

                    Value::Number(left / right)
                }
                TokenType::EqualEqual => {
                    let right = b.right.eval()?;
                    let left = b.left.eval()?;

                    Value::Bool(left == right)
                }
                TokenType::BangEqual => {
                    let right = b.right.eval()?;
                    let left = b.left.eval()?;

                    Value::Bool(left != right)
                }
                TokenType::Greater => {
                    let right = match b.right.eval()? {
                        Value::Number(number) => number,
                        val => bail!(
                            "Type Error: Cannot compare greatness of a {}.",
                            val.as_str()
                        ),
                    };
                    let left = match b.left.eval()? {
                        Value::Number(number) => number,
                        val => bail!(
                            "Type Error: Cannot compare greatness of a {}.",
                            val.as_str()
                        ),
                    };

                    Value::Bool(left > right)
                }
                TokenType::GreaterEqual => {
                    let right = match b.right.eval()? {
                        Value::Number(number) => number,
                        val => bail!(
                            "Type Error: Cannot compare greater-than-equal of a {}.",
                            val.as_str()
                        ),
                    };
                    let left = match b.left.eval()? {
                        Value::Number(number) => number,
                        val => bail!(
                            "Type Error: Cannot compare greater-than-equal of a {}.",
                            val.as_str()
                        ),
                    };

                    Value::Bool(left >= right)
                }
                TokenType::Less => {
                    let right = match b.right.eval()? {
                        Value::Number(number) => number,
                        val => bail!("Type Error: Cannot compare lessness of a {}.", val.as_str()),
                    };
                    let left = match b.left.eval()? {
                        Value::Number(number) => number,
                        val => bail!("Type Error: Cannot compare lessness of a {}.", val.as_str()),
                    };

                    Value::Bool(left < right)
                }
                TokenType::LessEqual => {
                    let right = match b.right.eval()? {
                        Value::Number(number) => number,
                        val => bail!(
                            "Type Error: Cannot compare lesser-than-equal of a {}.",
                            val.as_str()
                        ),
                    };
                    let left = match b.left.eval()? {
                        Value::Number(number) => number,
                        val => bail!(
                            "Type Error: Cannot compare lesser-than-equal of a {}.",
                            val.as_str()
                        ),
                    };

                    Value::Bool(left <= right)
                }
                _ => bail!("Invalid binary operator."),
            },
            Expr::Grouping(g) => g.expression.eval()?,
        })
    }
}
