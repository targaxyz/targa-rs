//! The one result type shared by the Targa tools against spam, scams and abuse.
//!
//! Every tool (`targa-unmask`, `targa-contacts`, `targa-links`, `targa-lookalike`,
//! `targa-qr`, `targa-profile`) reports what it found as a [`Finding`]: what it is,
//! where it sits in the original input, how sure the tool is, and why. Findings from
//! different tools can be put in one list and handled by the same code.
//!
//! ```
//! use targa_finding::{Confidence, Finding, Kind, Span};
//!
//! let text = "call me: nine 1 two 555 0100";
//! let finding = Finding::new(Kind::Contact, "phone", "9125550100")
//!     .at(Span::new(9, 28))
//!     .confidence(Confidence::High)
//!     .because("digits_as_words", "digits written as words: nine, two");
//!
//! assert_eq!(finding.span.unwrap().slice(text), Some("nine 1 two 555 0100"));
//! assert_eq!(finding.reasons[0].code, "digits_as_words");
//! ```
//!
//! The crate has no dependencies and works without the standard library. The `serde`
//! feature adds `Serialize` and `Deserialize`.
#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

/// What a finding is, in broad terms. The finding's `label` says exactly what.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[non_exhaustive]
pub enum Kind {
    /// Text written to slip past filters: invisible characters, spaced letters,
    /// look-alike letters, leetspeak.
    Disguise,
    /// A way to reach someone off the platform: phone number, email, messenger handle.
    Contact,
    /// A link, including hidden and disguised ones.
    Link,
    /// A name, username or domain that copies a protected one.
    Lookalike,
    /// A QR code in an image.
    QrCode,
    /// Wording typical of a scam or spam category.
    Wording,
}

impl Kind {
    /// The name used in JSON and in the Python and JavaScript packages.
    ///
    /// ```
    /// assert_eq!(targa_finding::Kind::QrCode.as_str(), "qr_code");
    /// ```
    pub const fn as_str(self) -> &'static str {
        match self {
            Kind::Disguise => "disguise",
            Kind::Contact => "contact",
            Kind::Link => "link",
            Kind::Lookalike => "lookalike",
            Kind::QrCode => "qr_code",
            Kind::Wording => "wording",
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// How sure the tool is. Act on [`Confidence::High`] automatically; treat
/// [`Confidence::Low`] as a hint for a person or for a score.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Confidence {
    /// Could well be innocent.
    Low,
    /// Likely, but honest text can look like this.
    #[default]
    Medium,
    /// Honest text almost never looks like this.
    High,
}

impl Confidence {
    /// The name used in JSON and in the Python and JavaScript packages.
    ///
    /// ```
    /// assert_eq!(targa_finding::Confidence::High.as_str(), "high");
    /// ```
    pub const fn as_str(self) -> &'static str {
        match self {
            Confidence::Low => "low",
            Confidence::Medium => "medium",
            Confidence::High => "high",
        }
    }
}

impl fmt::Display for Confidence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A range of bytes in the original input, `start..end`.
///
/// Offsets are UTF-8 bytes, as Rust strings index. [`Span::utf16`] and
/// [`Span::chars`] convert for JavaScript and Python callers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Span {
    /// First byte of the range.
    pub start: usize,
    /// One past the last byte of the range.
    pub end: usize,
}

impl Span {
    /// A span over `start..end`. If `end` is before `start` the span is empty at `start`.
    ///
    /// ```
    /// let span = targa_finding::Span::new(3, 8);
    /// assert_eq!(span.len(), 5);
    /// ```
    pub const fn new(start: usize, end: usize) -> Self {
        Span {
            start,
            end: if end < start { start } else { end },
        }
    }

    /// Length in bytes.
    pub const fn len(self) -> usize {
        self.end - self.start
    }

    /// True when the span covers nothing.
    pub const fn is_empty(self) -> bool {
        self.end == self.start
    }

    /// The part of `text` this span covers, or `None` if the span does not fit
    /// `text` or cuts a character in half. Never panics.
    ///
    /// ```
    /// use targa_finding::Span;
    /// assert_eq!(Span::new(0, 2).slice("héllo"), None); // cuts é in half
    /// assert_eq!(Span::new(0, 3).slice("héllo"), Some("hé"));
    /// assert_eq!(Span::new(2, 99).slice("héllo"), None);
    /// ```
    pub fn slice(self, text: &str) -> Option<&str> {
        text.get(self.start..self.end)
    }

    /// The same range counted in characters (Unicode scalar values), as Python
    /// indexes strings. `None` under the same conditions as [`Span::slice`].
    ///
    /// ```
    /// use targa_finding::Span;
    /// assert_eq!(Span::new(3, 6).chars("héllo"), Some((2, 5)));
    /// ```
    pub fn chars(self, text: &str) -> Option<(usize, usize)> {
        let before = text.get(..self.start)?.chars().count();
        let inside = self.slice(text)?.chars().count();
        Some((before, before + inside))
    }

    /// The same range counted in UTF-16 code units, as JavaScript indexes strings.
    /// `None` under the same conditions as [`Span::slice`].
    ///
    /// ```
    /// use targa_finding::Span;
    /// assert_eq!(Span::new(5, 8).utf16("😀 abc"), Some((3, 6)));
    /// ```
    pub fn utf16(self, text: &str) -> Option<(usize, usize)> {
        let before = text.get(..self.start)?.encode_utf16().count();
        let inside = self.slice(text)?.encode_utf16().count();
        Some((before, before + inside))
    }
}

/// One reason behind a finding: usually the trick that hid it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Reason {
    /// A short stable name to match on in code, such as `spaced_letters`. Codes are
    /// lower-case with underscores and do not change between releases.
    pub code: String,
    /// One plain-English sentence for a moderator. The wording may change between
    /// releases; match on `code`.
    pub detail: String,
}

/// One thing a tool found.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Finding {
    /// What it is, in broad terms.
    pub kind: Kind,
    /// What it is exactly, as a short stable name: `phone`, `whatsapp`, `invite`,
    /// `spaced_letters`. Each tool lists its labels.
    pub label: String,
    /// What was found, in its plain form: the phone number in digits, the link as a
    /// URL, the protected name that was copied.
    pub value: String,
    /// Where it sits in the original input, when the input is text.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub span: Option<Span>,
    /// Which part of the input it was found in, when the input has parts: `name`,
    /// `bio`, `avatar`.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub field: Option<String>,
    /// How sure the tool is.
    pub confidence: Confidence,
    /// Why: the tricks that hid it and the rules that matched.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub reasons: Vec<Reason>,
}

impl Finding {
    /// A finding with medium confidence, no position and no reasons yet.
    ///
    /// ```
    /// use targa_finding::{Finding, Kind};
    /// let f = Finding::new(Kind::Link, "invite", "https://chat.whatsapp.com/abc");
    /// assert_eq!(f.kind, Kind::Link);
    /// ```
    pub fn new(kind: Kind, label: impl Into<String>, value: impl Into<String>) -> Self {
        Finding {
            kind,
            label: label.into(),
            value: value.into(),
            span: None,
            field: None,
            confidence: Confidence::default(),
            reasons: Vec::new(),
        }
    }

    /// Sets where the finding sits in the original input.
    #[must_use]
    pub fn at(mut self, span: Span) -> Self {
        self.span = Some(span);
        self
    }

    /// Sets which part of the input the finding is in.
    #[must_use]
    pub fn in_field(mut self, field: impl Into<String>) -> Self {
        self.field = Some(field.into());
        self
    }

    /// Sets how sure the tool is.
    #[must_use]
    pub fn confidence(mut self, confidence: Confidence) -> Self {
        self.confidence = confidence;
        self
    }

    /// Adds a reason.
    #[must_use]
    pub fn because(mut self, code: impl Into<String>, detail: impl Into<String>) -> Self {
        self.reasons.push(Reason {
            code: code.into(),
            detail: detail.into(),
        });
        self
    }

    /// True when one of the reasons has this code.
    ///
    /// ```
    /// use targa_finding::{Finding, Kind};
    /// let f = Finding::new(Kind::Contact, "email", "a@example.com").because("spelled_out", "at and dot written as words");
    /// assert!(f.has_reason("spelled_out"));
    /// ```
    pub fn has_reason(&self, code: &str) -> bool {
        self.reasons.iter().any(|r| r.code == code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn span_never_panics() {
        let text = "a😀b";
        for start in 0..8 {
            for end in 0..8 {
                let span = Span::new(start, end);
                let _ = span.slice(text);
                let _ = span.chars(text);
                let _ = span.utf16(text);
            }
        }
        assert_eq!(Span::new(5, 2), Span::new(5, 5));
    }

    #[test]
    fn ordering() {
        assert!(Confidence::Low < Confidence::Medium && Confidence::Medium < Confidence::High);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn json_shape() {
        let f = Finding::new(Kind::QrCode, "link", "https://example.com")
            .in_field("avatar")
            .confidence(Confidence::High);
        let json = serde_json::to_string(&f).unwrap();
        assert_eq!(
            json,
            r#"{"kind":"qr_code","label":"link","value":"https://example.com","field":"avatar","confidence":"high"}"#
        );
        assert_eq!(serde_json::from_str::<Finding>(&json).unwrap(), f);
    }
}
