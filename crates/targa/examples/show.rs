//! Prints what `targa::scan` finds in a text.
//!
//!     cargo run -p targa --example show -- "add me on ｗｈａｔｓａｐｐ +1 912 555 0100"

fn main() {
    let text = std::env::args().nth(1).unwrap_or_default();
    for f in targa::scan(&text) {
        let reasons: Vec<&str> = f.reasons.iter().map(|r| r.code.as_str()).collect();
        let written = f.span.and_then(|s| s.slice(&text)).unwrap_or("");
        println!(
            "{:<9} {:<18} {:<6} {:?} [{}] {:?}",
            f.kind,
            f.label,
            f.confidence,
            f.value,
            reasons.join(", "),
            written
        );
    }
}
