//! Any text, any options: `scan_with` never panics, and every span is a
//! slice of the text, in order.
//!
//!     cargo +nightly fuzz run scan

#![no_main]

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use targa::{scan_with, AllowList, Confidence, Protected, ScanOptions};

#[derive(Arbitrary, Debug)]
struct Input {
    text: String,
    protected: Vec<String>,
    allow: Vec<String>,
    switches: u8,
    floor: u8,
}

fuzz_target!(|input: Input| {
    let s = input.switches;
    let mut options = ScanOptions::new()
        .unmask(s & 1 != 0)
        .contacts(s & 2 != 0)
        .links(s & 4 != 0)
        .lookalike(s & 8 != 0)
        .min_confidence([Confidence::Low, Confidence::Medium, Confidence::High][input.floor as usize % 3])
        .allow(AllowList {
            phones: input.allow.clone(),
            emails: input.allow.clone(),
            handles: input.allow.clone(),
            domains: input.allow,
        });
    if s & 16 != 0 {
        options = options.protected(Protected::new(&input.protected));
    }
    let found = scan_with(&input.text, &options);
    let mut last = (0, 0);
    for f in &found {
        assert!(f.confidence >= options.min_confidence);
        let span = f.span.expect("every finding has a span");
        assert!(span.slice(&input.text).is_some(), "{f:?}");
        assert!((span.start, span.end) >= last);
        last = (span.start, span.end);
    }
});
