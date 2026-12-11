# targa-finding

The one result type shared by the Targa tools against spam, scams and abuse.

Every tool reports what it found as a `Finding`: what it is, where it sits in the
original input, how sure the tool is, and why. Findings from different tools go in
one list and are handled by the same code.

```rust
use targa_finding::{Confidence, Finding, Kind, Span};

let text = "call me: nine 1 two 555 0100";
let finding = Finding::new(Kind::Contact, "phone", "9125550100")
    .at(Span::new(9, 28))
    .confidence(Confidence::High)
    .because("digits_as_words", "digits written as words: nine, two");

assert_eq!(finding.span.unwrap().slice(text), Some("nine 1 two 555 0100"));
```

You rarely add this crate yourself: the tools re-export it. It has no dependencies
and works without the standard library. The `serde` feature adds JSON support.

MIT licence. Built and used by [Targa](https://targa.dev).
