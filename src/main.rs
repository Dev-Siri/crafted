use std::env::{self};

use anyhow::Result;

use crate::runner::Runner;

mod runner;

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let runner = Runner::new();

    if args.len() > 1 {
        runner.run_file()?;
    } else {
        runner.run_prompt()?;
    }

    Ok(())
}
