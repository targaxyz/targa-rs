//! [`scan`]: the text tools on one message, in one call.

use crate::{Confidence, Finding};
#[allow(unused_imports)]
use crate::{Kind, Span};

/// The platform's own contacts and domains, never reported by any tool:
/// the support line, the help address, the official accounts, your domains.
///
/// - `phones`: in any format; only digits are compared, and a number matches
///   with or without its country code when seven or more digits agree from
///   the end.
/// - `emails`: case does not matter.
/// - `handles`: with or without "@", case aside; allowed under every app, in
///   messenger links, and never checked as look-alikes.
/// - `domains`: the domain and its subdomains, for links and for the emails
///   at them.
///
/// ```
/// use targa::{scan_with, AllowList, ScanOptions};
///
/// let options = ScanOptions::new().allow(AllowList {
///     phones: vec!["+1 800 555 0199".into()],
///     emails: vec!["help@example.com".into()],
///     handles: vec!["@example_support".into()],
///     domains: vec!["example.com".into()],
/// });
/// let text = "Call 1-800-555-0199, mail help@example.com, see https://example.com/help or t.me/example_support";
/// assert!(scan_with(text, &options).is_empty());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AllowList {
    /// Phone numbers.
    pub phones: Vec<String>,
    /// Email addresses.
    pub emails: Vec<String>,
    /// Handles and usernames.
    pub handles: Vec<String>,
    /// Domains.
    pub domains: Vec<String>,
}

impl AllowList {
    #[cfg(feature = "contacts")]
    fn to_contacts(&self) -> targa_contacts::AllowList {
        targa_contacts::AllowList {
            phones: self.phones.clone(),
            emails: self.emails.clone(),
            handles: self.handles.clone(),
            domains: self.domains.clone(),
        }
    }

    #[cfg(feature = "profile")]
    pub(crate) fn to_profile(&self) -> targa_profile::AllowList {
        targa_profile::AllowList {
            phones: self.phones.clone(),
            emails: self.emails.clone(),
            handles: self.handles.clone(),
            domains: self.domains.clone(),
        }
    }

    #[allow(dead_code)]
    fn allows_handle(&self, handle: &str) -> bool {
        let handle = handle.trim_start_matches('@');
        self.handles
            .iter()
            .any(|a| a.trim_start_matches('@').eq_ignore_ascii_case(handle))
    }
}

/// What [`scan_with`] looks for and what it leaves out. One allow list
/// applies to every tool.
///
/// Every switch is on by default; a switch whose tool's feature is off does
/// nothing.
///
/// ```
/// use targa::{scan_with, Confidence, ScanOptions};
///
/// let options = ScanOptions::new().links(false).min_confidence(Confidence::Medium);
/// let found = scan_with("call +1 912 555 0100, see https://example.org", &options);
/// assert_eq!(found.len(), 1);
/// assert_eq!(found[0].label, "phone");
/// ```
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct ScanOptions {
    /// Report disguised text, and look for contacts and links again once
    /// the disguises are undone.
    pub unmask: bool,
    /// Report contacts.
    pub contacts: bool,
    /// Report links.
    pub links: bool,
    /// Check handles, @mentions, email domains and link hosts against
    /// [`ScanOptions::protected`].
    pub lookalike: bool,
    /// Report scam wording.
    pub wording: bool,
    /// Report payment details.
    pub payments: bool,
    /// Leave out findings below this confidence. `Low` by default, which
    /// reports everything.
    pub min_confidence: Confidence,
    /// The platform's own contacts and domains.
    pub allow: AllowList,
    /// Names, usernames and domains to protect. `None` (the default) means
    /// no look-alike check.
    #[cfg(feature = "lookalike")]
    pub protected: Option<targa_lookalike::Protected>,
}

impl Default for ScanOptions {
    fn default() -> Self {
        ScanOptions {
            unmask: true,
            contacts: true,
            links: true,
            lookalike: true,
            wording: true,
            payments: true,
            min_confidence: Confidence::Low,
            allow: AllowList::default(),
            #[cfg(feature = "lookalike")]
            protected: None,
        }
    }
}

impl ScanOptions {
    /// Everything on, nothing allowed, nothing protected.
    ///
    /// ```
    /// let options = targa::ScanOptions::new();
    /// assert!(options.unmask && options.contacts && options.links);
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Turns disguised-text findings, and the second look at unmasked text,
    /// on or off.
    ///
    /// ```
    /// let options = targa::ScanOptions::new().unmask(false);
    /// assert!(!options.unmask);
    /// ```
    #[must_use]
    pub fn unmask(mut self, on: bool) -> Self {
        self.unmask = on;
        self
    }

    /// Turns contact findings on or off.
    ///
    /// ```
    /// let options = targa::ScanOptions::new().contacts(false);
    /// assert!(!options.contacts);
    /// ```
    #[must_use]
    pub fn contacts(mut self, on: bool) -> Self {
        self.contacts = on;
        self
    }

    /// Turns link findings on or off.
    ///
    /// ```
    /// let options = targa::ScanOptions::new().links(false);
    /// assert!(!options.links);
    /// ```
    #[must_use]
    pub fn links(mut self, on: bool) -> Self {
        self.links = on;
        self
    }

    /// Turns the look-alike check on or off (it also needs a protected list).
    ///
    /// ```
    /// let options = targa::ScanOptions::new().lookalike(false);
    /// assert!(!options.lookalike);
    /// ```
    #[must_use]
    pub fn lookalike(mut self, on: bool) -> Self {
        self.lookalike = on;
        self
    }

    /// Turns scam-wording findings on or off.
    ///
    /// ```
    /// let options = targa::ScanOptions::new().wording(false);
    /// assert!(!options.wording);
    /// ```
    #[must_use]
    pub fn wording(mut self, on: bool) -> Self {
        self.wording = on;
        self
    }

    /// Turns payment-detail findings on or off.
    ///
    /// ```
    /// let options = targa::ScanOptions::new().payments(false);
    /// assert!(!options.payments);
    /// ```
    #[must_use]
    pub fn payments(mut self, on: bool) -> Self {
        self.payments = on;
        self
    }

    /// Sets the lowest confidence reported.
    ///
    /// ```
    /// use targa::{Confidence, ScanOptions};
    /// assert_eq!(ScanOptions::new().min_confidence(Confidence::High).min_confidence, Confidence::High);
    /// ```
    #[must_use]
    pub fn min_confidence(mut self, lowest: Confidence) -> Self {
        self.min_confidence = lowest;
        self
    }

    /// Sets the allow list.
    ///
    /// ```
    /// use targa::{AllowList, ScanOptions};
    /// let allow = AllowList { domains: vec!["example.com".into()], ..AllowList::default() };
    /// assert_eq!(ScanOptions::new().allow(allow.clone()).allow, allow);
    /// ```
    #[must_use]
    pub fn allow(mut self, allow: AllowList) -> Self {
        self.allow = allow;
        self
    }

    /// Sets the names, usernames and domains to protect.
    ///
    /// ```
    /// use targa::{scan_with, Kind, Protected, ScanOptions};
    ///
    /// let options = ScanOptions::new().protected(Protected::new(["binance", "binance.com"]));
    /// let found = scan_with("DM @binance_support or visit binance-login.com", &options);
    /// let copies: Vec<&str> = found.iter().filter(|f| f.kind == Kind::Lookalike).map(|f| f.label.as_str()).collect();
    /// assert_eq!(copies, ["username", "domain"]);
    /// ```
    #[cfg(feature = "lookalike")]
    #[must_use]
    pub fn protected(mut self, protected: targa_lookalike::Protected) -> Self {
        self.protected = Some(protected);
        self
    }
}

/// Every finding of the text tools in `text`, with the default options:
/// [`scan_with`] and [`ScanOptions::default`].
///
/// ```
/// # #[cfg(all(feature = "contacts", feature = "unmask"))] {
/// let found = targa::scan("add me on ｗｈａｔｓａｐｐ: +1 912 555 0100");
/// assert!(found.iter().any(|f| f.label == "whatsapp"));
/// # }
/// ```
pub fn scan(text: &str) -> Vec<Finding> {
    scan_with(text, &ScanOptions::default())
}

/// Every finding of the text tools in `text`, in the order of their place
/// in the text.
///
/// In order:
///
/// 1. **unmask**: disguised words, as findings of kind [`Kind::Disguise`],
///    and the unmasked text with a map back to the original.
/// 2. **contacts** and **links**: on the original text and on the unmasked
///    text. A contact or link found only in the unmasked text is placed
///    back on the original with `Unmasked::original_span` and gets the
///    reason `found_after_unmasking`. One found in both is reported once,
///    from the original text, with the reasons of both.
/// 3. **payments**: payment details, as [`Kind::Contact`] findings with a
///    `payment_` label. A contact that overlaps one is dropped: the payment
///    detail says more.
/// 4. **wording**: scam wording, as [`Kind::Wording`] findings with the
///    category as label.
/// 5. **lookalike**, when [`ScanOptions::protected`] is set: @mentions and
///    messenger handles are checked as usernames, link hosts and email
///    domains as domains. Payment details are not checked. Each finding has
///    the span of what it checked.
/// 6. Findings under [`ScanOptions::min_confidence`] are dropped, and the
///    rest are sorted by span, start then end; findings at the same place
///    keep the order above.
///
/// Every span is a byte range of `text`. A contact can also be a link (a
/// `wa.me` link is both); then there is one finding of each kind.
///
/// ```
/// # #[cfg(all(feature = "unmask", feature = "contacts", feature = "links"))] {
/// use targa::{scan_with, Kind, ScanOptions};
///
/// // A Cyrillic "е" in "mе" hides the link from the link finder.
/// let text = "join t . mе/fx_mike_demo now";
/// let found = scan_with(text, &ScanOptions::default());
/// let link = found.iter().find(|f| f.kind == Kind::Link).unwrap();
/// assert_eq!(link.value, "https://t.me/fx_mike_demo");
/// assert!(link.has_reason("found_after_unmasking"));
/// assert_eq!(link.span.unwrap().slice(text), Some("t . mе/fx_mike_demo"));
/// assert!(found.iter().any(|f| f.kind == Kind::Disguise && f.label == "mixed_script"));
/// # }
/// ```
///
/// Linear in the length of the text, as each tool is; never panics.
#[cfg_attr(
    not(any(
        feature = "unmask",
        feature = "contacts",
        feature = "links",
        feature = "lookalike",
        feature = "wording",
        feature = "payments"
    )),
    allow(unused_variables)
)]
pub fn scan_with(text: &str, options: &ScanOptions) -> Vec<Finding> {
    #[allow(unused_mut)]
    let mut found: Vec<Finding> = Vec::new();

    #[cfg(feature = "unmask")]
    #[cfg_attr(
        not(any(feature = "contacts", feature = "links")),
        allow(unused_variables)
    )]
    let unmasked = options.unmask.then(|| {
        let thorough = targa_unmask::Options::thorough();
        found.extend(targa_unmask::findings_with(text, &thorough));
        targa_unmask::unmask_mapped(text, &thorough)
    });

    #[cfg(feature = "contacts")]
    if options.contacts {
        let contact_options = targa_contacts::Options {
            allow: options.allow.to_contacts(),
            ..targa_contacts::Options::default()
        };
        let find = |t: &str| targa_contacts::find_with(t, &contact_options);
        #[cfg(feature = "unmask")]
        found.extend(both_ways(text, unmasked.as_ref(), &find));
        #[cfg(not(feature = "unmask"))]
        found.extend(find(text));
    }

    #[cfg(feature = "links")]
    if options.links {
        let link_options = options
            .allow
            .domains
            .iter()
            .fold(targa_links::FindOptions::new(), |o, d| o.allow(d.as_str()));
        let find = |t: &str| targa_links::findings_with(t, &link_options);
        #[cfg(feature = "unmask")]
        let mut links = both_ways(text, unmasked.as_ref(), &find);
        #[cfg(not(feature = "unmask"))]
        let mut links = find(text);
        // A messenger link to an allowed handle is the platform's own.
        links.retain(|f| {
            f.label == "web"
                || !targa_links::app_link(&f.value)
                    .handle_or_code
                    .is_some_and(|h| options.allow.allows_handle(&h))
        });
        found.extend(links);
    }

    #[cfg(feature = "payments")]
    if options.payments {
        let payments = targa_payments::find(text);
        // A payment detail says more than the contact it may also be (the
        // email of a PayPal account, the phone of a Zelle one).
        found.retain(|f| {
            f.kind != Kind::Contact
                || !payments.iter().any(|p| match (f.span, p.span) {
                    (Some(a), Some(b)) => a.start < b.end && b.start < a.end,
                    _ => false,
                })
        });
        found.extend(payments);
    }

    #[cfg(feature = "wording")]
    if options.wording {
        found.extend(targa_wording::find(text));
    }

    #[cfg(feature = "lookalike")]
    if options.lookalike {
        if let Some(protected) = &options.protected {
            let copies = lookalikes(text, &found, protected, &options.allow);
            found.extend(copies);
        }
    }

    found.retain(|f| f.confidence >= options.min_confidence);
    found.sort_by_key(|f| {
        f.span
            .map_or((usize::MAX, usize::MAX), |s| (s.start, s.end))
    });
    found
}

/// Runs `find` on the text and, when there is one, on its unmasked form;
/// see [`scan_with`].
#[cfg(all(feature = "unmask", any(feature = "contacts", feature = "links")))]
fn both_ways(
    text: &str,
    unmasked: Option<&targa_unmask::Unmasked>,
    find: &dyn Fn(&str) -> Vec<Finding>,
) -> Vec<Finding> {
    let mut found = find(text);
    let Some(unmasked) = unmasked.filter(|u| u.text != text) else {
        return found;
    };
    let original = found.len();
    for mut extra in find(&unmasked.text) {
        let Some(span) = extra.span else { continue };
        let span = unmasked.original_span(span.start..span.end);
        if span.is_empty() {
            continue;
        }
        let same = found[..original].iter_mut().find(|f| {
            f.kind == extra.kind
                && f.span
                    .is_some_and(|s| s.start < span.end && span.start < s.end)
        });
        match same {
            Some(kept) => {
                for reason in extra.reasons {
                    if !kept.has_reason(&reason.code) {
                        kept.reasons.push(reason);
                    }
                }
            }
            None => {
                extra.span = Some(span);
                if !extra.has_reason("found_after_unmasking") {
                    extra = extra.because(
                        "found_after_unmasking",
                        "Found once the disguised text around it was read as plain text.",
                    );
                }
                found.push(extra);
            }
        }
    }
    found
}

/// The @mentions in `text`: "@" after a start, space or punctuation, then
/// letters, digits, "_" and inner dots. Linear.
#[cfg(feature = "lookalike")]
fn mentions(text: &str) -> Vec<(Span, &str)> {
    let bytes = text.as_bytes();
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'@' && (i == 0 || !(word(bytes[i - 1]) || bytes[i - 1] == b'.')) {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len()
                && (word(bytes[end])
                    || (bytes[end] == b'.' && end + 1 < bytes.len() && word(bytes[end + 1])))
            {
                end += 1;
            }
            if end - start >= 3 && end - start <= 64 {
                out.push((Span::new(i, end), &text[start..end]));
            }
            i = end.max(i + 1);
        } else {
            i += 1;
        }
    }
    out
}

/// Look-alikes of the protected list among the handles, mentions, emails
/// and link hosts of a text.
#[cfg(feature = "lookalike")]
fn lookalikes(
    text: &str,
    found: &[Finding],
    protected: &targa_lookalike::Protected,
    allow: &AllowList,
) -> Vec<Finding> {
    let mut checks: Vec<(Span, bool, String)> = Vec::new(); // span, is a domain, what
    for (span, name) in mentions(text) {
        checks.push((span, false, name.to_owned()));
    }
    for finding in found {
        let Some(span) = finding.span else { continue };
        match (finding.kind, finding.label.as_str()) {
            (Kind::Link, _) => checks.push((span, true, finding.value.clone())),
            (Kind::Contact, "email") => {
                if let Some((_, domain)) = finding.value.rsplit_once('@') {
                    checks.push((span, true, domain.to_owned()));
                }
            }
            (Kind::Contact, "phone") => {}
            // A wallet or a card number is not a name.
            (Kind::Contact, label) if label.starts_with("payment_") => {}
            (Kind::Contact, _) if !finding.value.is_empty() => {
                checks.push((span, false, finding.value.clone()));
            }
            _ => {}
        }
    }
    let mut out: Vec<Finding> = Vec::new();
    for (span, domain, what) in checks {
        let hit = if domain {
            protected.check_domain(&what)
        } else if allow.allows_handle(&what) {
            None
        } else {
            protected.check_username(&what)
        };
        let Some(hit) = hit else { continue };
        // One finding per place and protected entry.
        let seen = out.iter().any(|f| {
            f.value == hit.value
                && f.span
                    .is_some_and(|s| s.start < span.end && span.start < s.end)
        });
        if !seen {
            out.push(hit.at(span));
        }
    }
    out
}

#[cfg(all(test, feature = "lookalike"))]
mod tests {
    use super::*;

    #[test]
    fn finds_mentions() {
        let text = "@ab hi @alice_1, mail bob@example.com, @carol.d. and @@dave";
        let names: Vec<&str> = mentions(text).into_iter().map(|(_, n)| n).collect();
        assert_eq!(names, ["alice_1", "carol.d", "dave"]);
        assert!(mentions("@").is_empty() && mentions("").is_empty());
    }
}
