use std::io::Write;

use anyhow::Result;
use tokio::{
    fs,
    io::{self, AsyncBufReadExt, BufReader},
};

use crate::{lexer::Lexer, parser::Parser};

pub struct Runner;

trait Execute {
    fn execute(&self, source: String) -> Result<()>;
}

impl Runner {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn run_file(&self, path: &String) -> Result<()> {
        let source_code = fs::read_to_string(path).await?;
        self.execute(source_code)
    }

    pub async fn run_prompt(&self) -> Result<()> {
        let mut line = String::new();
        let mut reader = BufReader::new(io::stdin());

        println!("crafted REPL.");
        println!("Enter `exit` to quit the REPL.");

        loop {
            line.clear();
            print!("> ");
            std::io::stdout().flush()?;

            reader.read_line(&mut line).await?;

            if line == "exit" {
                break;
            }

            match self.execute(line.clone()) {
                Ok(_) => {}
                Err(err) => println!("Error: {}", err.to_string()),
            };
        }

        Ok(())
    }
}

impl Execute for Runner {
    fn execute(&self, source: String) -> Result<()> {
        let mut lexer = Lexer::new(source);

        let tokens = lexer.scan()?;

        for token in &tokens {
            println!("{:#?}", token);
        }

        let mut parser = Parser::new(tokens);
        let parsed = parser.parse()?;

        println!("{:#?}", parsed);

        Ok(())
    }
}
