use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 || args.len() > 3 {
        eprintln!("Usage: pdfextract <file.pdf> [output.txt | -]");
        std::process::exit(1);
    }

    let input = &args[1];
    let bytes = fs::read(input).expect("Failed to read file");
    let text = pdf_extract::extract_text_from_mem(&bytes).expect("Failed to extract text");

    match args.get(2).map(String::as_str) {
        Some("-") => {
            io::stdout()
                .write_all(text.as_bytes())
                .expect("Failed to write to stdout");
        }
        Some(path) => fs::write(path, &text).expect("Failed to write output"),
        None => {
            let output = Path::new(input).with_extension("txt");
            fs::write(&output, &text).expect("Failed to write output");
            eprintln!("Extracted text to {}", output.display());
        }
    }
}
