use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: pdfextract <file.pdf>");
        std::process::exit(1);
    }

    let input = &args[1];
    let bytes = fs::read(input).expect("Failed to read file");
    let text = pdf_extract::extract_text_from_mem(&bytes).expect("Failed to extract text");

    let output = Path::new(input).with_extension("txt");
    fs::write(&output, &text).expect("Failed to write output");

    println!("Extracted text to {}", output.display());
}
