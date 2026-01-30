use lopdf::Document;
use std::{fs, vec};

use rusty_pdf::{PDFSigningDocument, Watermark, Font};

fn main() {
    let doc_mem = fs::read("examples/data/pdf_example.pdf").unwrap_or(vec![]);

    let doc = Document::load_mem(&doc_mem).unwrap_or_default();

    let mut test_doc = PDFSigningDocument::new(doc);

    // test_doc.add_watermark(Watermark::Text { text: "CONFIDENTIAL DOCUMENT".to_string(), font: Font::Helvetica, pages: None }).expect("add_watermark failed");
    test_doc.add_watermark(Watermark::Image { path: "examples/data/signature_example.png".to_string(), pages: Some(vec![1u32]) }).expect("add_watermark failed");

    test_doc.finished().save("watermarked_pdf.pdf").unwrap();
} 