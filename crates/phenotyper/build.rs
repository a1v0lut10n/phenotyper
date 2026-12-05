// SPDX-License-Identifier: Apache-2.0
//! Generates the parser of the Phenotyper language from its grammar,
//! with grammr.
//!
//! `src/parser/phenotyper.grammr` is the one grammar. The parser grammr
//! makes of it is one self-contained source file, written to `OUT_DIR`
//! and included by `src/parser/mod.rs`; nothing generated is checked
//! in, and a change to the grammar needs nothing but a build.
//!
//! Beside it goes `terminals.rs`: the text of every terminal the
//! grammar gives as a literal, by its name, so that a syntax error can
//! say `;` where the grammar says `Semicolon`.

use std::path::PathBuf;
use std::process::exit;

fn main() {
    let grammar = "src/parser/phenotyper.grammr";
    println!("cargo:rerun-if-changed={grammar}");
    println!("cargo:rerun-if-changed=build.rs");
    let text = match std::fs::read_to_string(grammar) {
        Ok(text) => text,
        Err(error) => fail(grammar, &error.to_string()),
    };
    // An LR parser: the grammar has no conflicts. A change that gives it
    // one fails the build here, with the conflict (but for a shift or a
    // non-empty reduction against an empty one, which grammr prefers
    // without saying: see ADR-0001), and so does one that
    // breaks a check of the grammar's `constraints` section.
    let parser = match grammr::generate::generate(&text) {
        Ok(parser) => parser,
        Err(error) => fail(grammar, &error.to_string()),
    };
    let out = match std::env::var("OUT_DIR") {
        Ok(out) => PathBuf::from(out),
        Err(error) => fail("OUT_DIR", &error.to_string()),
    };
    if let Err(error) = std::fs::write(out.join("phenotyper.rs"), parser) {
        fail("the parser of the Phenotyper language", &error.to_string());
    }

    let grammar = match grammr::grammar::Grammar::parse(&text) {
        Ok(grammar) => grammar,
        Err(error) => fail(grammar, &error.to_string()),
    };
    let mut terminals = String::from(
        "/// The text of a terminal the grammar gives as a literal.\n\
         pub fn literal(name: &str) -> Option<&'static str> {\n    match name {\n",
    );
    for terminal in &grammar.terminals {
        if let Some(grammr::lexer::Recognizer::Literal(text)) = &terminal.recognizer {
            terminals.push_str(&format!("        {:?} => Some({text:?}),\n", terminal.name));
        }
    }
    terminals.push_str("        _ => None,\n    }\n}\n");
    if let Err(error) = std::fs::write(out.join("terminals.rs"), terminals) {
        fail(
            "the terminals of the Phenotyper language",
            &error.to_string(),
        );
    }
}

fn fail(what: &str, message: &str) -> ! {
    eprintln!("{what}: {message}");
    exit(1)
}
