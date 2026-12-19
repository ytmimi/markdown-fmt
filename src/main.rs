#![allow(missing_docs)]

use clap::Parser;
use markdown_fmt::{FormatBuilder, rewrite_markdown_with_builder};
use std::fs;
use std::path::PathBuf;
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Input Markdown (.md) file.
    input: PathBuf,
    /// Whether to emit output to stdout. Otherwise the content of the
    /// original file will be overwritten
    #[arg(long, default_value_t = false)]
    stdout: bool,
    /// echo the input to stderr before formatting.
    #[arg(long, default_value_t = false)]
    echo: bool,
    /// Fail before writing output if formatting a second time changes it.
    #[arg(long, default_value_t = false)]
    idempotent: bool,
    /// The max width to use when reformatting paragraphs.
    #[arg(short, long)]
    max_width: Option<usize>,
    /// Should text reflow when max width is also configured.
    #[arg(short, long)]
    reflow_text: bool,
}

fn main() -> Result<(), anyhow::Error> {
    tracing_subscriber::registry()
        .with(fmt::layer().with_writer(std::io::stderr))
        .with(EnvFilter::from_env("MARKDOWN_FMT_LOG"))
        .init();

    let cli = Cli::parse();

    let input = fs::read_to_string(&cli.input)?;
    if cli.echo {
        eprintln!("{input}");
    }
    let mut builder = FormatBuilder::default();
    builder
        .max_width(cli.max_width)
        .reflow_text(cli.reflow_text);
    let result = rewrite_markdown_with_builder(&input, builder.clone())?;

    if cli.idempotent {
        let second_pass = rewrite_markdown_with_builder(&result, builder)?;
        anyhow::ensure!(
            result == second_pass,
            "Formatting {} is not idempotent",
            cli.input.display()
        );
    }

    if cli.stdout {
        print!("{result}");
    } else if result != input {
        fs::write(&cli.input, result)?;
    }

    Ok(())
}
