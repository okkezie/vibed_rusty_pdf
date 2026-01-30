use lopdf::Document;
use std::fs;

use rusty_pdf::PDFSigningDocument;

fn main() {
    let doc_mem = fs::read("examples/data/pdf_example.pdf").unwrap_or(vec![]);

    let doc = Document::load_mem(&doc_mem).unwrap_or_default();

    let mut test_doc = PDFSigningDocument::new(doc);

    test_doc.add_watermark("CONFIDENTIAL DOCUMENT").expect("add_watermark failed");

    test_doc.finished().save("watermarked_pdf.pdf").unwrap();
}