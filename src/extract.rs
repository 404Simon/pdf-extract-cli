use std::fs;
use std::io::{self, Write};
use std::path::Path;

use anyhow::{Context, Result};

use crate::cli::Args;

pub fn run(args: &Args) -> Result<()> {
    let first = args.first_page;
    let last = args.last_page.unwrap_or(usize::MAX);
    if last < first {
        anyhow::bail!("last page ({last}) must be >= first page ({first})");
    }

    let bytes = fs::read(&args.input)
        .with_context(|| format!("failed to read {}", args.input.display()))?;
    let text = extract_text(&bytes, first, last).context("failed to extract text")?;

    match &args.output {
        Some(out) if out.as_os_str() == "-" => io::stdout()
            .write_all(text.as_bytes())
            .context("failed to write to stdout"),
        Some(out) => write_file(out, &text),
        None => {
            let out = args.input.with_extension("txt");
            write_file(&out, &text)?;
            eprintln!("Extracted text to {}", out.display());
            Ok(())
        }
    }
}

fn write_file(path: &Path, text: &str) -> Result<()> {
    fs::write(path, text).with_context(|| format!("failed to write {}", path.display()))
}

fn extract_text(bytes: &[u8], first: usize, last: usize) -> Result<String> {
    if first == 1 && last == usize::MAX {
        return pdf_extract::extract_text_from_mem(bytes).context("extracting full document");
    }

    let pages = pdf_extract::extract_text_from_mem_by_pages(bytes).context("extracting pages")?;
    let start = (first - 1).min(pages.len());
    let end = last.min(pages.len()).max(start);
    Ok(pages[start..end].join("\n"))
}
