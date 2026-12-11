//! `targa::scan` with every default tool, and the re-exports.

#![cfg(all(
    feature = "unmask",
    feature = "contacts",
    feature = "links",
    feature = "lookalike"
))]

use targa::{scan, scan_with, AllowList, Confidence, Kind, Protected, ScanOptions};

#[test]
fn spans_sorted_and_inside_the_text() {
    let text =
        "Ｆｒｅｅ coins! write to sampleuser (at) gmail (dot) com, call nine one two 555 0100, \
                or join chat . whatsapp . com/AbC123 — @binance_supp0rt";
    let options = ScanOptions::new().protected(Protected::new(["binance"]));
    let found = scan_with(text, &options);
    let mut last = (0, 0);
    for f in &found {
        let span = f.span.expect("every finding has a span");
        assert!(span.slice(text).is_some(), "{f:?}");
        assert!((span.start, span.end) >= last, "sorted by span");
        last = (span.start, span.end);
    }
    for kind in [Kind::Disguise, Kind::Contact, Kind::Link, Kind::Lookalike] {
        assert!(found.iter().any(|f| f.kind == kind), "{kind}");
    }
}

#[test]
fn reported_once_after_unmasking() {
    // The plain number is found in the original; the unmasked text finds it
    // again: one finding, from the original.
    let text = "my wһatsapp is 912 555 0100"; // Cyrillic "һ"
    let found = scan(text);
    let contacts: Vec<_> = found.iter().filter(|f| f.kind == Kind::Contact).collect();
    assert_eq!(contacts.len(), 1);
    assert!(!contacts[0].has_reason("found_after_unmasking"));
    assert!(
        contacts[0].has_reason("app_named"),
        "reasons merged from the unmasked copy"
    );
}

#[test]
fn switches_and_floor() {
    let text = "Ｆｒｅｅ: +1 912 555 0100, https://example.org";
    let none = ScanOptions::new()
        .unmask(false)
        .contacts(false)
        .links(false)
        .wording(false)
        .payments(false);
    assert!(scan_with(text, &none).is_empty());
    let only_links = ScanOptions::new()
        .unmask(false)
        .contacts(false)
        .wording(false)
        .payments(false);
    assert!(scan_with(text, &only_links)
        .iter()
        .all(|f| f.kind == Kind::Link));
    let high = ScanOptions::new().min_confidence(Confidence::High);
    assert!(scan_with(text, &high)
        .iter()
        .all(|f| f.confidence == Confidence::High));
}

#[test]
fn allow_list_reaches_every_tool() {
    let options = ScanOptions::new()
        .allow(AllowList {
            phones: vec!["+1 800 555 0199".into()],
            emails: vec!["help@example.com".into()],
            handles: vec!["example_support".into()],
            domains: vec!["example.com".into()],
        })
        .protected(Protected::new(["example_support", "example.com"]));
    let text = "1-800-555-0199 help@example.com https://www.example.com t.me/example_support @example_support";
    // The allow list covers contacts, links and look-alikes; wording (which
    // may read a bare list of support contacts as a support pitch) is not
    // about any one contact.
    assert!(scan_with(text, &options.wording(false)).is_empty());
}

#[test]
fn lookalikes_need_a_protected_list() {
    let text = "support at @paypa1_help and paypal-login.com";
    assert!(scan(text).iter().all(|f| f.kind != Kind::Lookalike));
    let options = ScanOptions::new().protected(Protected::new(["paypal", "paypal.com"]));
    let copies: Vec<_> = scan_with(text, &options)
        .into_iter()
        .filter(|f| f.kind == Kind::Lookalike)
        .collect();
    assert_eq!(copies.len(), 2);
    assert!(copies.iter().all(|f| f.value.starts_with("paypal")));
    let off = options.lookalike(false);
    assert!(scan_with(text, &off)
        .iter()
        .all(|f| f.kind != Kind::Lookalike));
}

#[test]
fn modules_are_the_tools() {
    assert!(!targa::unmask::findings("fr\u{435}e").is_empty());
    assert!(!targa::contacts::find("call +1 912 555 0100").is_empty());
    assert!(!targa::links::findings("t.me/+AbC").is_empty());
    assert!(targa::lookalike::Protected::new(["acme"])
        .check_username("acm3")
        .is_some());
    // One Finding type across the tools.
    let _: Vec<targa::Finding> = targa::contacts::find("x");
}

#[test]
fn nothing_in_ordinary_text() {
    assert!(scan("See you at 7, the cafe on Main St. Bring the 2024 report.").is_empty());
}

#[cfg(feature = "profile")]
#[test]
fn profiles() {
    use targa::{scan_profile, Profile, Risk};
    let profile = Profile::new()
        .display_name("Mia")
        .username("paypa1_support")
        .bio("free usdt");
    let plain = scan_profile(&profile, &ScanOptions::new());
    assert_eq!(plain.risk, Risk::Low);
    let protected = ScanOptions::new().protected(Protected::new(["paypal"]));
    let report = scan_profile(&profile, &protected);
    assert!(report.findings.iter().any(|f| f.kind == Kind::Lookalike));
    assert_eq!(report.risk, Risk::High);
}

#[cfg(feature = "serde")]
#[test]
fn findings_serialize() {
    let json = serde_json::to_string(&scan("call +1 912 555 0100")).unwrap();
    assert!(json.contains("\"kind\":\"contact\""));
}

#[cfg(feature = "qr")]
#[test]
fn qr_is_there() {
    assert!(targa::qr::scan(b"not an image").is_err());
}

#[cfg(all(feature = "wording", feature = "payments"))]
#[test]
fn wording_and_payments() {
    let text = "Guaranteed 30% weekly profit! Deposit USDT to TJCnKsPa7y5okkXvQAidZBzqx3QyQ6sxMW or Zelle 646-555-0177";
    let options = ScanOptions::new().protected(Protected::new(["binance"]));
    let found = scan_with(text, &options);
    let wording = found.iter().find(|f| f.kind == Kind::Wording).unwrap();
    assert_eq!(wording.label, "investment");
    assert_eq!(wording.confidence, Confidence::High);
    let tron = found.iter().find(|f| f.label == "payment_tron").unwrap();
    assert_eq!(tron.kind, Kind::Contact);
    assert_eq!(tron.value, "TJCnKsPa7y5okkXvQAidZBzqx3QyQ6sxMW");
    // The Zelle number is one finding, the payment detail, not also a phone.
    assert!(found.iter().any(|f| f.label == "payment_zelle"));
    assert!(found.iter().all(|f| f.label != "phone"));
    // Payment details are never look-alikes.
    assert!(found.iter().all(|f| f.kind != Kind::Lookalike));

    let off = ScanOptions::new().wording(false).payments(false);
    let found = scan_with(text, &off);
    assert!(found
        .iter()
        .all(|f| f.kind != Kind::Wording && !f.label.starts_with("payment_")));
    assert!(found.iter().any(|f| f.label == "phone"));
}

#[cfg(all(feature = "wording", feature = "payments"))]
#[test]
fn modules_are_reexported() {
    assert_eq!(targa::wording::CATEGORIES.len(), 10);
    assert!(targa::payments::labels().contains(&"payment_iban"));
}
