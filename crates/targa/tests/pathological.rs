//! Long and odd inputs: `scan` stays fast and never panics. Each tool is
//! linear on its own; this checks that running them together is too.

use std::time::{Duration, Instant};

use targa::{scan_with, ScanOptions};

#[test]
fn long_inputs_are_fast() {
    #[allow(unused_mut)]
    let mut options = ScanOptions::new();
    #[cfg(feature = "lookalike")]
    {
        options = options.protected(targa::Protected::new([
            "binance",
            "binance.com",
            "Example Support",
        ]));
    }
    for piece in [
        "a",
        "1 ",
        "@a ",
        "@binance_",
        "t.me/a ",
        "a.co ",
        "a@example.com ",
        "f r e e ",
        "fr\u{200b}ee ",
        "ｆｒｅｅ ",
        "р",
        "😀",
        "\u{301}",
        "at dot ",
        "nine ",
        "+1 ",
        "binance.com.",
    ] {
        let text = piece.repeat(100_000 / piece.len() + 1);
        let start = Instant::now();
        let found = scan_with(&text, &options);
        let took = start.elapsed();
        println!("{piece:?}: {took:?}");
        assert!(took < Duration::from_secs(5), "{piece:?} took {took:?}");
        assert!(found
            .iter()
            .all(|f| f.span.is_some_and(|s| s.slice(&text).is_some())));
    }
}
