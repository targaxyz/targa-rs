//! The Targa toolkit against spam, scams and abuse, in one dependency.
//!
//! Each tool is a module, behind a feature named after it, and every tool
//! reports what it finds as the same [`Finding`]:
//!
//! | Module | Feature | Finds |
//! |---|---|---|
//! | [`unmask`] | `unmask` (default) | Text disguised to slip past filters: fancy letters, spaced letters, look-alike letters, invisible characters, leetspeak. |
//! | [`contacts`] | `contacts` (default) | Phone numbers, emails and messenger handles, also written to get past a filter. |
//! | [`links`] | `links` (default) | Links, also hidden and disguised ones, and the app they lead to. |
//! | [`lookalike`] | `lookalike` (default) | Names, usernames and domains that copy the ones you protect. |
//! | [`wording`] | `wording` (default) | The wording of scams in ten categories and five languages: investment, job, romance, giveaway, marketplace, impersonation, phishing, adult, account sales, extortion. |
//! | [`payments`] | `payments` (default) | Payment details: crypto addresses checked by checksum, recovery phrases, payment handles and links, gift-card requests, IBANs, card numbers, requests for bank details. |
//! | [`profile`] | `profile` (default) | All of the above on a user profile, and a risk level. |
//! | `qr` | `qr` (off) | QR codes in images, and in profile pictures. Needs Rust 1.85.1. |
//!
//! [`scan`] runs the text tools on a message in one call:
//!
//! ```
//! # #[cfg(all(feature = "unmask", feature = "contacts", feature = "links"))] {
//! use targa::{scan, Kind};
//!
//! let text = "Ｆ Ｒ Ｅ Ｅ crypto, write me on ｗｈａｔｓａｐｐ +1 912 555 0100 or t . me/fx_mike_demo";
//! let found = scan(text);
//! let kinds: Vec<Kind> = found.iter().map(|f| f.kind).collect();
//! assert!(kinds.contains(&Kind::Disguise) && kinds.contains(&Kind::Contact) && kinds.contains(&Kind::Link));
//! for finding in &found {
//!     assert!(finding.span.unwrap().slice(text).is_some());
//! }
//! # }
//! ```
//!
//! and [`scan_profile`] checks a profile:
//!
//! ```
//! # #[cfg(feature = "profile")] {
//! use targa::{scan_profile, Profile, Risk, ScanOptions};
//!
//! let profile = Profile::new().display_name("Mike | WhatsApp +1 912 555 0187").bio("guaranteed profit");
//! assert_eq!(scan_profile(&profile, &ScanOptions::default()).risk, Risk::High);
//! # }
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod scan;

pub use targa_finding::{self, Confidence, Finding, Kind, Reason, Span};

pub use scan::{scan, scan_with, AllowList, ScanOptions};

/// Undo the text tricks that hide words from filters: the
/// [targa-unmask](https://docs.rs/targa-unmask) crate.
#[cfg(feature = "unmask")]
pub use targa_unmask as unmask;

/// Find phone numbers, emails and messenger handles: the
/// [targa-contacts](https://docs.rs/targa-contacts) crate.
#[cfg(feature = "contacts")]
pub use targa_contacts as contacts;

/// Find links, including hidden and disguised ones: the
/// [targa-links](https://docs.rs/targa-links) crate.
#[cfg(feature = "links")]
pub use targa_links as links;

/// Find look-alikes of protected names, usernames and domains: the
/// [targa-lookalike](https://docs.rs/targa-lookalike) crate.
#[cfg(feature = "lookalike")]
pub use targa_lookalike as lookalike;

/// Find the wording of scams and abuse: the
/// [targa-wording](https://docs.rs/targa-wording) crate.
#[cfg(feature = "wording")]
pub use targa_wording as wording;

/// Find payment details: the
/// [targa-payments](https://docs.rs/targa-payments) crate.
#[cfg(feature = "payments")]
pub use targa_payments as payments;

/// Read QR codes in images: the [targa-qr](https://docs.rs/targa-qr) crate.
#[cfg(feature = "qr")]
pub use targa_qr as qr;

/// Check user profiles: the [targa-profile](https://docs.rs/targa-profile)
/// crate.
#[cfg(feature = "profile")]
pub use targa_profile as profile;

/// The list of protected names, usernames and domains
/// ([`lookalike::Protected`]).
#[cfg(feature = "lookalike")]
pub use targa_lookalike::Protected;

#[cfg(feature = "profile")]
pub use targa_profile::{Avatar, Profile, ProfileReport, Risk};

/// Checks a profile with the same [`ScanOptions`] as [`scan`]: the allow
/// list, the protected list, the switches and the minimum confidence. For
/// every option of the profile check, use [`profile::scan_profile`] with
/// [`profile::ProfileOptions`].
///
/// ```
/// use targa::{scan_profile, AllowList, Profile, Risk, ScanOptions};
///
/// let options = ScanOptions::new().allow(AllowList {
///     phones: vec!["+1 800 555 0199".into()],
///     ..AllowList::default()
/// });
/// let profile = Profile::new().display_name("Example Support +1 800 555 0199");
/// assert_eq!(scan_profile(&profile, &options).risk, Risk::None);
/// ```
#[cfg(feature = "profile")]
pub fn scan_profile(profile: &Profile, options: &ScanOptions) -> ProfileReport {
    #[allow(unused_mut)]
    let mut profile_options = targa_profile::ProfileOptions::new()
        .allow(options.allow.to_profile())
        .disguise(options.unmask)
        .contacts(options.contacts)
        .links(options.links)
        .wording(options.wording)
        .payments(options.payments)
        .min_confidence(options.min_confidence);
    #[cfg(feature = "lookalike")]
    if let (true, Some(protected)) = (options.lookalike, &options.protected) {
        profile_options = profile_options.protected(protected.clone());
    }
    targa_profile::scan_profile(profile, &profile_options)
}

/// The examples in the README, run as tests.
#[cfg(all(
    doctest,
    feature = "unmask",
    feature = "contacts",
    feature = "links",
    feature = "lookalike",
    feature = "wording",
    feature = "payments",
    feature = "profile"
))]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
