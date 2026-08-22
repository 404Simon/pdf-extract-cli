use std::path::PathBuf;

use clap::Parser;

/// Extract text from PDF files.
#[derive(Debug, Parser)]
#[command(name = "pdfextract", version, about)]
pub struct Args {
    /// First page to extract (1-based).
    #[arg(short = 'f', long, value_name = "INT", default_value_t = 1)]
    pub first_page: usize,

    /// Last page to extract (1-based). Defaults to the last page of the document.
    #[arg(short = 'l', long, value_name = "INT")]
    pub last_page: Option<usize>,

    /// Input PDF file.
    #[arg(value_name = "PDF")]
    pub input: PathBuf,

    /// Output text file, or "-" to write to stdout. Defaults to <PDF>.txt.
    #[arg(value_name = "OUT")]
    pub output: Option<PathBuf>,
}
