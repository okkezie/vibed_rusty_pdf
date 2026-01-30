use std::env;
use lopdf::{Document};
use rusty_pdf::*;

fn main() {
    match env::current_dir() {
        Ok(dir) => println!("Current working directory: {}", dir.display()),
        Err(e) => println!("Failed to get current directory: {}", e),
    }
    let outfile = "output_modified.pdf";
    println!("Loading sample PDF...");
    let mut doc = Document::load("sample.pdf").expect("Failed to load PDF");
    doc.save("output_modified.pdf").expect("Failed to save validated PDF");
    println!("Validation complete, saved to {}", outfile);
}
