use std::env::{self};

use anyhow::{Result, bail};

use crate::runner::Runner;

mod expr;
mod lexer;
mod parser;
mod runner;
mod stmt;
mod token;

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let runner = Runner::new();

    if args.len() > 1 {
        let Some(path) = args.get(1) else {
            bail!("Source file path is empty.")
        };

        runner.run_file(path).await?;
    } else {
        runner.run_prompt().await?;
    }

    Ok(())
}
