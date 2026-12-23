//! CLI для блокирующего CI-гейта golden-векторов PH-S1-D06.

use std::{fs, process};

use ph_dna::golden::check_vectors;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 || args[1] != "--check" {
        eprintln!("usage: dna_lint --check <vectors.json>");
        process::exit(2);
    }
    let json = match fs::read(&args[2]) {
        Ok(content) => content,
        Err(error) => {
            eprintln!("cannot read {}: {error}", args[2]);
            process::exit(2);
        }
    };
    match check_vectors(&json) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
        }
        Err(error) => {
            eprintln!("FAIL: {error}");
            process::exit(1);
        }
    }
}
