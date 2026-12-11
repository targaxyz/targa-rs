# targa

[![CI](https://github.com/targaxyz/targa-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/targaxyz/targa-rs/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/targa.svg)](https://crates.io/crates/targa)
[![docs.rs](https://docs.rs/targa/badge.svg)](https://docs.rs/targa)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

The Targa toolkit against spam, scams and abuse in one dependency: disguised text, off-platform contacts, hidden links, look-alike names, scam wording, payment details, QR codes and scam profiles, in Rust.

Each Targa tool is its own small crate. This one brings them together: one
line in `Cargo.toml`, one `Finding` type for everything, and `scan(text)`,
which runs the text tools on a message in the right order. It assumes no
platform: chat apps, dating apps, job boards, marketplaces, comment
sections.

## Install

```sh
cargo add targa
```

Rust 1.71 or later with the default features. The `qr` feature needs Rust
1.85.1, because the QR decoder does. No `unsafe` in any of the crates.

## Features

One feature per tool, named after it. Each tool is re-exported as a module.

| Feature | Default | Module | Tool | Finds |
|---|---|---|---|---|
| `unmask` | on | `targa::unmask` | [targa-unmask](https://github.com/targaxyz/targa-unmask-rs) | Text disguised to slip past filters: fancy, spaced and look-alike letters, invisible characters, leetspeak. |
| `contacts` | on | `targa::contacts` | [targa-contacts](https://github.com/targaxyz/targa-contacts-rs) | Phone numbers, emails and messenger handles, also written to get past a filter. |
| `links` | on | `targa::links` | [targa-links](https://github.com/targaxyz/targa-links-rs) | Links, also hidden and disguised ones, and the app they lead to. |
| `lookalike` | on | `targa::lookalike` | [targa-lookalike](https://github.com/targaxyz/targa-lookalike-rs) | Names, usernames and domains that copy the ones you protect. |
| `wording` | on | `targa::wording` | [targa-wording](https://github.com/targaxyz/targa-wording-rs) | The wording of scams in ten categories (investment, job, romance, giveaway, marketplace, impersonation, phishing, adult, account sales, extortion) and five languages. |
| `payments` | on | `targa::payments` | [targa-payments](https://github.com/targaxyz/targa-payments-rs) | Payment details: crypto addresses checked by checksum, recovery phrases, payment handles and links, gift-card requests, IBANs, masked card numbers, requests for bank details. |
| `profile` | on | `targa::profile` | [targa-profile](https://github.com/targaxyz/targa-profile-rs) | All of the above on a user profile, and a risk level. |
| `qr` | off | `targa::qr` | [targa-qr](https://github.com/targaxyz/targa-qr-rs) | QR codes in images, and in profile pictures. Brings image decoding; Rust 1.85.1. |
| `serde` | off | | | `Serialize` and `Deserialize` on findings; profiles read from JSON. |

`Finding`, `Kind`, `Confidence`, `Span` and `Reason`
([targa-finding](https://github.com/targaxyz/targa-rs/tree/main/crates/targa-finding))
are at the top: `targa::Finding`.

```toml
# Only what you need:
targa = { version = "0.2", default-features = false, features = ["contacts", "links"] }
```

## Example

```rust
use targa::{scan, scan_with, scan_profile, Kind, Profile, Protected, Risk, ScanOptions};

// A message: every finding, each with its place in the text.
let text = "Ｆｒｅｅ crypto 💰 join t . mе/fx_mike_demo or call nine one two 555 0100";
for finding in scan(text) {
    println!("{} {} {:?} at {:?}", finding.kind, finding.label, finding.value, finding.span.unwrap().slice(text));
}
let found = scan(text);
assert!(found.iter().any(|f| f.kind == Kind::Link && f.value == "https://t.me/fx_mike_demo"));
assert!(found.iter().any(|f| f.label == "phone" && f.value == "9125550100"));

// Your support team, protected against copies.
let options = ScanOptions::new().protected(Protected::new(["Example Support", "example_support", "example.com"]));
let found = scan_with("write to @examp1e_support", &options);
assert!(found.iter().any(|f| f.kind == Kind::Lookalike));

// Scam wording and a checked wallet address.
let found = scan("Guaranteed 30% weekly profit! Deposit USDT to TJCnKsPa7y5okkXvQAidZBzqx3QyQ6sxMW");
assert!(found.iter().any(|f| f.kind == Kind::Wording && f.label == "investment"));
assert!(found.iter().any(|f| f.label == "payment_tron"));

// A profile.
let profile = Profile::new().display_name("Mike | WhatsApp +1 912 555 0187").bio("GUARANTEED 30% weekly profit");
let report = scan_profile(&profile, &options);
assert_eq!(report.risk, Risk::High);
```

## What `scan` does, in order

1. **unmask**: reports disguised words (`Kind::Disguise`) and makes an
   unmasked copy of the text with a map back to the original.
2. **contacts** and **links**: run on the original text and on the unmasked
   copy. A contact or link found only in the copy is placed back on the
   original (`Unmasked::original_span`) and gets the reason
   `found_after_unmasking`; one found in both is reported once, from the
   original text, with the reasons of both. A `wa.me` link is both a
   contact and a link: one finding of each kind.
3. **payments**: payment details (`Kind::Contact` with a `payment_` label;
   card numbers masked, recovery phrases never echoed). A contact that
   overlaps one is dropped: the Zelle number is reported once, as the
   payment detail.
4. **wording**: scam wording (`Kind::Wording`, the category as label).
5. **lookalike**, when `ScanOptions` carries a `Protected` list: @mentions
   and messenger handles are checked as usernames, link hosts and email
   domains as domains (`Kind::Lookalike`, with the span of what was
   checked). Payment details are not.
6. Findings under the minimum confidence are dropped; the rest are sorted by
   span (start, then end), in a stable order.

Every span is a byte range of the text you passed. `scan` uses the default
options; `scan_with` takes `ScanOptions`:

| Option | Default | Meaning |
|---|---|---|
| `unmask`, `contacts`, `links`, `lookalike`, `wording`, `payments` | `true` | Each tool on or off (a tool whose feature is off does nothing). |
| `min_confidence` | `Low` | Leave out findings below this. |
| `allow` | empty | One `AllowList` for every tool: `phones`, `emails`, `handles` (also messenger links and look-alikes), `domains` (links and the emails at them). |
| `protected` | `None` | With `lookalike`: the names, usernames and domains to protect. |

`scan_profile(&Profile, &ScanOptions)` checks a profile with the same
options; `targa::profile::scan_profile` with `ProfileOptions` gives every
option of the profile check.

## Limits

This crate adds no detection of its own: what each tool finds and misses is
in its README. `scan` reads one string; the profile check reads one profile.
A finding is a signal, not a verdict.

## Licence

MIT, see [LICENSE](LICENSE).

Built and used by [Targa](https://targa.dev)
