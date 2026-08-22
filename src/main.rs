mod cli;
mod extract;

use anyhow::Result;
use clap::Parser;

fn main() -> Result<()> {
    extract::run(&cli::Args::parse())
}
