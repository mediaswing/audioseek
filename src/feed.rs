//! A podcast's feed: fetching it, and finding its episodes and when each was
//! published. Reads RSS 2.0, which nearly every podcast uses, and Atom.

use std::sync::OnceLock;
use std::time::Duration;

use anyhow::{Context, bail};
use quick_xml::events::attributes::Attribute;
use quick_xml::events::{BytesRef, BytesStart, Event};

use crate::i18n::t;

/// The largest feed read. Feeds with thousands of episodes and their show
/// notes can run to tens of megabytes.
const MAX_FEED_BYTES: u64 = 100 * 1024 * 1024;

/// When an episode was published, as the feed writes it: the date is the one
/// the publisher gave, not moved to this computer's time zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PubDate {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    /// Seconds after midnight, for putting episodes on the same day in order.
    pub seconds: u32,
}

impl PubDate {
    /// As early, unreleased versions named files: `2026-03-05`.
    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// The date as the current language writes it, such as `05/03/2026`.
    pub fn in_words(self) -> String {
        t!(
            "date",
            day = format!("{:02}", self.day),
            month = format!("{:02}", self.month),
            year = format!("{:04}", self.year),
        )
    }

    /// Minutes since a fixed day long ago, to tell how far apart two dates are.
    pub fn minutes(self) -> i64 {
        // Counted from March, so that a leap day is the last of its year.
        let (year, month) = (i64::from(self.year), i64::from(self.month));
        let (year, month) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
        let days = year * 365 + year / 4 - year / 100 + year / 400 + (153 * month + 2) / 5 + i64::from(self.day);
        days * 24 * 60 + i64::from(self.seconds / 60)
    }

    /// As files are named: day, month, two-digit year, then the hour on the
    /// 24-hour clock and the minute, as `05-03-26-14-30`. The time is as the
    /// feed gives it, in the feed's own time zone; without one, it is `00-00`.
    pub fn file_stem(self) -> String {
        let minutes = self.seconds / 60;
        format!("{:02}-{:02}-{:02}-{:02}-{:02}", self.day, self.month, self.year % 100, minutes / 60, minutes % 60)
    }
}

/// An episode with something to download.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Episode {
    pub title: String,
    pub url: String,
    /// What the feed identifies it by: RSS's `<guid>` or Atom's `<id>`.
    pub guid: Option<String>,
    /// The type the feed gives the file, such as `audio/mpeg`.
    pub mime: Option<String>,
    pub date: Option<PubDate>,
    /// The file's size in bytes, if the feed gives it.
    pub length: Option<u64>,
}

/// What a feed holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Feed {
    pub title: Option<String>,
    /// In the feed's order, which is usually newest first.
    pub episodes: Vec<Episode>,
}

pub fn agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::Agent::config_builder()
            .max_redirects(10)
            .timeout_connect(Some(Duration::from_secs(20)))
            .timeout_recv_response(Some(Duration::from_secs(60)))
            // Long enough for the largest video episode on a slow connection,
            // but a connection that has died is given up on in the end.
            .timeout_recv_body(Some(Duration::from_secs(4 * 60 * 60)))
            // Some podcast hosts refuse requests that don't say what they are.
            .user_agent(concat!("PodcastDownloader/", env!("CARGO_PKG_VERSION")))
            .build()
            .into()
    })
}

/// Downloads and reads a feed. Blocks, so it runs on a background thread.
pub fn fetch(url: &str) -> anyhow::Result<Feed> {
    let parsed = url::Url::parse(url).with_context(|| t!("error-feed-address"))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        bail!(t!("error-feed-address"));
    }
    let mut reply = agent().get(url).call().with_context(|| t!("error-feed-download"))?;
    let charset = reply.body().charset().map(str::to_owned);
    let bytes = reply
        .body_mut()
        .with_config()
        .limit(MAX_FEED_BYTES)
        .read_to_vec()
        .with_context(|| t!("error-feed-download"))?;
    let mut feed = parse(&decode(&bytes, charset.as_deref()))?;
    // A few feeds give episode addresses relative to the feed's own.
    for episode in &mut feed.episodes {
        if let Ok(full) = parsed.join(&episode.url) {
            episode.url = full.into();
        }
    }
    Ok(feed)
}

/// An XML file's text, without any byte order mark. Text that is valid UTF-8 is
/// taken to be, as some files say they are in something else. Otherwise it is in
/// the encoding the file says, or else `charset`, the one its server gave.
pub fn decode(bytes: &[u8], charset: Option<&str>) -> String {
    let wide = match bytes {
        // UTF-16 without a byte order mark: "<" is followed or preceded by a zero.
        [b'<', 0, ..] => Some(encoding_rs::UTF_16LE),
        [0, b'<', ..] => Some(encoding_rs::UTF_16BE),
        _ => None,
    };
    if let Some(encoding) = encoding_rs::Encoding::for_bom(bytes).map(|(encoding, _)| encoding).or(wide) {
        return encoding.decode(bytes).0.into_owned();
    }
    if let Ok(text) = std::str::from_utf8(bytes) {
        return text.to_owned();
    }
    let known = |label: &str| encoding_rs::Encoding::for_label(label.as_bytes());
    let encoding =
        declared_encoding(bytes).as_deref().and_then(known).or(charset.and_then(known)).unwrap_or(encoding_rs::UTF_8);
    encoding.decode_without_bom_handling(bytes).0.into_owned()
}

/// The encoding named in `<?xml version="1.0" encoding="ISO-8859-1"?>`.
fn declared_encoding(bytes: &[u8]) -> Option<String> {
    let start = String::from_utf8_lossy(&bytes[..bytes.len().min(200)]);
    let declaration = start.trim_start().strip_prefix("<?xml")?.split("?>").next()?;
    let value = declaration.split_once("encoding")?.1.trim_start().strip_prefix('=')?.trim_start();
    let quote = value.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    value[1..].split(quote).next().map(str::to_owned)
}

/// Reads XML, allowing an `&` on its own, as in "Q & A". It should be written
/// `&amp;`, but feeds and OPML files made by hand often have it.
pub fn xml_reader(xml: &str) -> quick_xml::Reader<&[u8]> {
    let mut reader = quick_xml::Reader::from_str(xml);
    reader.config_mut().allow_dangling_amp = true;
    reader
}

/// Which element's text is being collected.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Title,
    Guid,
    /// A date, ranked by how good a source it is: lower is better.
    Date(u8),
}

/// An episode's file: its address, type and size.
type File = (String, Option<String>, Option<u64>);

/// The episode being read.
#[derive(Default)]
struct Draft {
    title: String,
    guid: Option<String>,
    /// The best date found so far, and how good a source it was: lower is better.
    date: Option<(u8, PubDate)>,
    enclosure: Option<File>,
    /// A `<media:content>`, used if there is no enclosure.
    media: Option<File>,
}

impl Draft {
    fn offer_date(&mut self, rank: u8, text: &str) {
        if let Some(date) = parse_date(text)
            && self.date.is_none_or(|(best, _)| rank < best)
        {
            self.date = Some((rank, date));
        }
    }

    fn finish(self) -> Option<Episode> {
        let (url, mime, length) = self.enclosure.or(self.media)?;
        let title = self.title.trim().to_owned();
        Some(Episode { title, url, guid: self.guid, mime, date: self.date.map(|(_, d)| d), length })
    }
}

/// The episodes in a feed's XML.
pub fn parse(xml: &str) -> anyhow::Result<Feed> {
    let mut reader = xml_reader(xml);
    let mut feed = Feed::default();
    let mut seen_feed = false;
    let mut draft: Option<Draft> = None;
    // The element whose text is wanted, how deep it is, and the text so far.
    let mut field: Option<(Field, usize)> = None;
    let mut text = String::new();
    let mut depth = 0usize;
    // How deep the channel's or feed's own title is, so an image's title isn't taken for it.
    let mut channel_depth = None;
    // How deep the episode is. Only what is directly inside it is about it: an
    // image, or the feed an Atom entry came from, has a title of its own.
    let mut item_depth = 0;
    // Some feeds list the same file twice; it is only downloaded once.
    let mut seen_urls = std::collections::HashSet::new();

    loop {
        let event = reader.read_event().with_context(|| t!("error-feed-invalid"))?;
        match event {
            Event::Start(e) => {
                depth += 1;
                let name = e.local_name();
                let name = name.as_ref();
                match name {
                    "rss" | "RDF" => seen_feed = true,
                    "channel" => channel_depth = Some(depth),
                    "feed" => {
                        seen_feed = true;
                        channel_depth = Some(depth);
                    }
                    "item" | "entry" => {
                        draft = Some(Draft::default());
                        item_depth = depth;
                    }
                    _ => {}
                }
                // <itunes:title> and other prefixed titles aren't the title.
                let plain = !e.name().as_ref().contains(':');
                let wanted = match (&draft, name) {
                    (Some(_), _) if item_depth + 1 != depth => None,
                    (Some(_), "title") if plain => Some(Field::Title),
                    (Some(_), "guid" | "id") if plain => Some(Field::Guid),
                    (Some(_), "pubDate" | "published" | "issued") => Some(Field::Date(0)),
                    (Some(_), "date") => Some(Field::Date(1)),
                    (Some(_), "updated") => Some(Field::Date(2)),
                    (None, "title") if plain && channel_depth.is_some_and(|d| d + 1 == depth) => Some(Field::Title),
                    _ => None,
                };
                if let Some(wanted) = wanted.filter(|_| field.is_none()) {
                    field = Some((wanted, depth));
                    text.clear();
                }
                if let Some(draft) = draft.as_mut() {
                    offer_file(draft, &e);
                }
            }
            Event::Empty(e) => {
                if let Some(draft) = draft.as_mut() {
                    offer_file(draft, &e);
                }
            }
            Event::Text(t) if field.is_some() => text.push_str(&t.xml10_content()),
            Event::CData(c) if field.is_some() => text.push_str(&c.into_inner()),
            Event::GeneralRef(r) if field.is_some() => text.push_str(&entity(&r)),
            Event::End(e) => {
                if let Some((which, at)) = field
                    && at == depth
                {
                    field = None;
                    match (which, draft.as_mut()) {
                        (Field::Title, Some(d)) => d.title = text.clone(),
                        (Field::Title, None) => {
                            let title = text.trim();
                            if feed.title.is_none() && !title.is_empty() {
                                feed.title = Some(title.to_owned());
                            }
                        }
                        (Field::Guid, Some(d)) => {
                            let guid = text.trim();
                            if d.guid.is_none() && !guid.is_empty() {
                                d.guid = Some(guid.to_owned());
                            }
                        }
                        (Field::Guid, None) => {}
                        (Field::Date(rank), Some(d)) => d.offer_date(rank, &text),
                        (Field::Date(_), None) => {}
                    }
                }
                if matches!(e.local_name().as_ref(), "item" | "entry")
                    && let Some(done) = draft.take().and_then(Draft::finish)
                    && seen_urls.insert(done.url.clone())
                {
                    feed.episodes.push(done);
                }
                depth = depth.saturating_sub(1);
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !seen_feed {
        bail!(t!("error-feed-not-podcast"));
    }
    Ok(feed)
}

/// Takes the file from an `<enclosure>`, Atom's `<link rel="enclosure">`, or a
/// `<media:content>`.
fn offer_file(draft: &mut Draft, e: &BytesStart) {
    let attr = |name: &str| {
        e.attributes()
            .flatten()
            .find(|a| a.key.local_name().as_ref() == name)
            .and_then(|a| attribute_value(&a))
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
    };
    // Feeds that don't know the size often give 0.
    let size = |name: &str| attr(name).and_then(|v| v.parse::<u64>().ok()).filter(|n| *n > 0);
    let name = e.local_name();
    let found = match name.as_ref() {
        "enclosure" => attr("url").map(|url| (url, attr("type"), size("length"))),
        "link" if attr("rel").as_deref() == Some("enclosure") => {
            attr("href").map(|url| (url, attr("type"), size("length")))
        }
        "content" if e.name().as_ref() != "content" => {
            // media:content, not Atom's own <content>.
            let kind = attr("type");
            let medium = attr("medium");
            let playable = |s: &str| s.starts_with("audio") || s.starts_with("video");
            if (kind.as_deref().is_some_and(playable) || medium.as_deref().is_some_and(playable))
                && draft.media.is_none()
            {
                draft.media = attr("url").map(|url| (url, kind, size("fileSize")));
            }
            None
        }
        _ => None,
    };
    if draft.enclosure.is_none() {
        draft.enclosure = found;
    }
}

/// An attribute's value, with entities such as `&amp;` and `&eacute;` replaced.
/// An `&` that doesn't start one, as in `?a=1&b=2`, is kept as it is.
pub fn attribute_value(attr: &Attribute) -> Option<String> {
    let value = |attr: &Attribute| {
        attr.normalized_value_with(quick_xml::XmlVersion::Implicit1_0, 4, named_entity).ok().map(|v| v.into_owned())
    };
    value(attr).or_else(|| value(&Attribute { key: attr.key, value: escape_bare_ampersands(&attr.value).into() }))
}

fn named_entity(name: &str) -> Option<&'static str> {
    quick_xml::escape::resolve_predefined_entity(name).or_else(|| quick_xml::escape::resolve_html5_entity(name))
}

/// `text` with `&amp;` for each `&` that doesn't start an entity.
fn escape_bare_ampersands(text: &str) -> String {
    let mut parts = text.split('&');
    let mut escaped = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let is_entity = part.split_once(';').is_some_and(|(name, _)| {
            named_entity(name).is_some() || matches!(BytesRef::new(name).resolve_char_ref(), Ok(Some(_)))
        });
        escaped.push_str(if is_entity { "&" } else { "&amp;" });
        escaped.push_str(part);
    }
    escaped
}

/// What an entity such as `&amp;`, `&#8217;` or `&eacute;` stands for.
fn entity(r: &BytesRef) -> String {
    let name: &str = r;
    if let Ok(Some(c)) = r.resolve_char_ref() {
        return c.to_string();
    }
    match name {
        "amp" => "&".into(),
        "lt" => "<".into(),
        "gt" => ">".into(),
        "apos" => "'".into(),
        "quot" => "\"".into(),
        _ => quick_xml::escape::resolve_html5_entity(name).map_or_else(|| format!("&{name};"), str::to_owned),
    }
}

/// Reads the dates podcast feeds use: RFC 822 as RSS asks for (`Tue, 05 Mar
/// 2024 10:00:00 GMT`), the ISO 8601 that Atom uses (`2024-03-05T10:00:00Z`),
/// and the looser forms some feeds use instead, such as a missing weekday,
/// full month names, or `March 5, 2024`.
pub fn parse_date(text: &str) -> Option<PubDate> {
    let text = text.trim();
    iso_date(text).or_else(|| written_date(text))
}

/// Reads a date someone typed: the day, month and year in numbers, as in
/// `5/3/2024` or `05.03.24`, the order every language of the app uses, or any
/// form [`parse_date`] reads. Any time of day is left off.
pub fn typed_date(text: &str) -> Option<PubDate> {
    let text = text.trim();
    let parts: Vec<&str> = text.split(['/', '.', '-', ' ']).filter(|p| !p.is_empty()).collect();
    let numbers: Option<Vec<u32>> = parts.iter().map(|p| p.parse().ok()).collect();
    let date = match numbers.as_deref() {
        Some(&[year, month, day]) if parts[0].len() == 4 => checked(year, month, day, 0),
        Some(&[day, month, year]) if parts[2].len() == 2 => checked(2000 + year, month, day, 0),
        Some(&[day, month, year]) => checked(year, month, day, 0),
        _ => parse_date(text),
    };
    date.map(|d| PubDate { seconds: 0, ..d })
}

fn iso_date(text: &str) -> Option<PubDate> {
    let bytes = text.as_bytes();
    if bytes.len() < 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let number = |range: std::ops::Range<usize>| text.get(range)?.parse::<u32>().ok();
    let (year, month, day) = (number(0..4)?, number(5..7)?, number(8..10)?);
    let seconds = match bytes.get(10) {
        Some(b'T' | b't' | b' ') => time_of_day(text.get(11..)?, text).unwrap_or(0),
        _ => 0,
    };
    checked(year, month, day, seconds)
}

fn written_date(text: &str) -> Option<PubDate> {
    let (mut year, mut month, mut day, mut seconds_found) = (None, None, None, None);
    for token in text.split(|c: char| c.is_whitespace() || c == ',').filter(|t| !t.is_empty()) {
        if token.contains(':') {
            // The first time of day found; "+05:30" and the like are time zones.
            if seconds_found.is_none() {
                seconds_found = time_of_day(token, text);
            }
        } else if let Some(m) = month_number(token) {
            month = month.or(Some(m));
        } else if token.bytes().all(|b| b.is_ascii_digit()) {
            let value: u32 = token.parse().ok()?;
            match token.len() {
                // Only the first: "0000" after the time is a time zone.
                4 if year.is_none() => year = Some(value),
                1 | 2 if day.is_none() => day = Some(value),
                2 if year.is_none() => year = Some(if value < 70 { 2000 + value } else { 1900 + value }),
                _ => {}
            }
        } else if token.len() > 4 && token.as_bytes()[0].is_ascii_digit() {
            // A day with a suffix, as in "5th".
            let digits: String = token.chars().take_while(char::is_ascii_digit).collect();
            if day.is_none() {
                day = digits.parse().ok();
            }
        } else if let Some(digits) = token
            .strip_suffix("st")
            .or(token.strip_suffix("nd"))
            .or(token.strip_suffix("rd"))
            .or(token.strip_suffix("th"))
            && day.is_none()
        {
            day = digits.parse().ok();
        }
    }
    checked(year?, month?, day?, seconds_found.unwrap_or(0))
}

/// The time `clock_text` gives, moved to the afternoon if `whole`, the date it
/// came from, says PM.
fn time_of_day(clock_text: &str, whole: &str) -> Option<u32> {
    const HALF_DAY: u32 = 12 * 3600;
    let seconds = clock(clock_text)?;
    // "PM", "p.m." or, joined to the time, "10:00PM".
    let says = |half: &str| {
        whole.split(|c: char| c.is_whitespace() || c == ',').any(|token| {
            let token = token.to_ascii_lowercase().replace('.', "");
            token.strip_suffix(half).is_some_and(|rest| rest.is_empty() || rest.ends_with(|c: char| c.is_ascii_digit()))
        })
    };
    Some(if seconds < HALF_DAY && says("pm") {
        seconds + HALF_DAY
    } else if (HALF_DAY..HALF_DAY + 3600).contains(&seconds) && says("am") {
        seconds - HALF_DAY
    } else {
        seconds
    })
}

/// `10:00:00`, `9:30` or `10:00`, with anything after the seconds (a time zone
/// or fraction) left off, as seconds after midnight.
fn clock(text: &str) -> Option<u32> {
    let two_digits = |part: &str, at_least: usize| {
        let digits: &str = &part[..part.bytes().take_while(u8::is_ascii_digit).count().min(2)];
        (digits.len() >= at_least).then(|| digits.parse::<u32>().ok()).flatten()
    };
    let mut parts = text.split(':');
    let first = parts.next()?;
    // The hours are all of the first part: "+05" is a time zone, not a time.
    if first.is_empty() || first.len() > 2 || !first.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let hours: u32 = first.parse().ok()?;
    let minutes = two_digits(parts.next()?, 2)?;
    let seconds = parts.next().and_then(|s| two_digits(s, 2)).unwrap_or(0);
    (hours < 24 && minutes < 60 && seconds < 61).then_some(hours * 3600 + minutes * 60 + seconds.min(59))
}

fn month_number(token: &str) -> Option<u32> {
    const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
    let lower = token.to_ascii_lowercase();
    let start = lower.trim_end_matches('.').get(..3)?;
    let index = MONTHS.iter().position(|m| *m == start)?;
    // "Mar" and "March" are months; "Marvel" is not.
    let full = [
        "january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november",
        "december",
    ][index];
    let word = lower.trim_end_matches('.');
    (full.starts_with(word) || word == "sept").then_some(index as u32 + 1)
}

fn checked(year: u32, month: u32, day: u32, seconds: u32) -> Option<PubDate> {
    let leap = (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    ((1900..=9999).contains(&year) && (1..=days).contains(&day)).then_some(PubDate {
        year: year as u16,
        month: month as u8,
        day: day as u8,
        seconds,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: u16, m: u8, d: u8) -> PubDate {
        PubDate { year: y, month: m, day: d, seconds: 0 }
    }

    #[test]
    fn reads_the_dates_feeds_use() {
        let at = |text: &str| parse_date(text).map(|d| (d.iso(), d.seconds));
        assert_eq!(at("Tue, 05 Mar 2024 10:00:00 GMT"), Some(("2024-03-05".into(), 36000)));
        assert_eq!(at("Tue, 5 Mar 2024 23:59:59 +0100"), Some(("2024-03-05".into(), 86399)));
        assert_eq!(at("5 March 2024 09:30 EST"), Some(("2024-03-05".into(), 34200)));
        assert_eq!(at("Wed, 06 Sept 2023 08:00:00 -0400"), Some(("2023-09-06".into(), 28800)));
        assert_eq!(at("March 5, 2024"), Some(("2024-03-05".into(), 0)));
        assert_eq!(at("Mon, 01 Jan 24 00:00:00 GMT"), Some(("2024-01-01".into(), 0)));
        assert_eq!(at("2024-03-05T22:15:00Z"), Some(("2024-03-05".into(), 80100)));
        assert_eq!(at("2024-03-05T22:15:00.000+01:00"), Some(("2024-03-05".into(), 80100)));
        assert_eq!(at("2024-03-05"), Some(("2024-03-05".into(), 0)));
        assert_eq!(at("Thu, 29 Feb 2024 12:00:00 GMT"), Some(("2024-02-29".into(), 43200)));
        // A single-digit hour, and a time zone written with a colon.
        assert_eq!(at("Tue, 5 Mar 2024 9:30:00 GMT"), Some(("2024-03-05".into(), 34200)));
        assert_eq!(at("Tue, 05 Mar 2024 10:00:00 +05:30"), Some(("2024-03-05".into(), 36000)));
        assert_eq!(at("Tue, 05 Mar 2024 +05:30"), Some(("2024-03-05".into(), 0)));
        // A time zone without its sign isn't the year.
        assert_eq!(at("Tue, 05 Mar 2024 10:00:00 0000"), Some(("2024-03-05".into(), 36000)));
        // The 12-hour clock.
        assert_eq!(at("March 5, 2024 10:00 PM"), Some(("2024-03-05".into(), 79200)));
        assert_eq!(at("March 5, 2024 10:00:00pm EST"), Some(("2024-03-05".into(), 79200)));
        assert_eq!(at("2024-03-05 9:30 p.m."), Some(("2024-03-05".into(), 77400)));
        assert_eq!(at("March 5, 2024 10:00 AM"), Some(("2024-03-05".into(), 36000)));
        assert_eq!(at("March 5, 2024 12:15 AM"), Some(("2024-03-05".into(), 900)));
        assert_eq!(at("March 5, 2024 12:15 PM"), Some(("2024-03-05".into(), 44100)));
    }

    #[test]
    fn reads_the_dates_people_type() {
        for text in
            ["05/03/2024", "5/3/2024", " 5.3.24 ", "05-03-2024", "5 3 2024", "2024-03-05", "5 March 2024", "5. 3. 2024"]
        {
            assert_eq!(typed_date(text), Some(date(2024, 3, 5)), "{text}");
        }
        for text in ["", "soon", "31/02/2024", "03/2024", "5/3/202", "12/31/2024"] {
            assert_eq!(typed_date(text), None, "{text}");
        }
        assert_eq!(date(2024, 3, 5).in_words(), "05/03/2024");
    }

    #[test]
    fn counts_the_minutes_between_dates() {
        let apart = |a: &str, b: &str| parse_date(b).unwrap().minutes() - parse_date(a).unwrap().minutes();
        assert_eq!(apart("2024-02-28T23:00:00", "2024-03-01T01:30:00"), 24 * 60 + 150, "a leap day");
        assert_eq!(apart("2023-12-31", "2024-01-01"), 24 * 60);
        assert_eq!(apart("2023-01-01", "2024-01-01"), 365 * 24 * 60);
    }

    #[test]
    fn refuses_what_isnt_a_date() {
        for text in ["", "yesterday", "Thu, 29 Feb 2023 12:00:00 GMT", "2024-13-01", "Marvel 5 2024", "31 Apr 2024"] {
            assert_eq!(parse_date(text), None, "{text}");
        }
    }

    #[test]
    fn reads_an_rss_feed() {
        let xml = r#"<?xml version="1.0"?>
<rss version="2.0" xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd" xmlns:media="http://search.yahoo.com/mrss/">
<channel>
  <title>Science &amp; Things</title>
  <image><title>Not the title</title><url>https://example.com/a.jpg</url></image>
  <item>
    <title><![CDATA[Episode 2: Rock & Roll]]></title>
    <itunes:title>Rock and Roll</itunes:title>
    <guid isPermaLink="false"> ep-2 </guid>
    <pubDate>Tue, 05 Mar 2024 10:00:00 GMT</pubDate>
    <enclosure url="https://cdn.example.com/ep2.mp3?x=1&amp;y=2" length="123" type="audio/mpeg"/>
  </item>
  <item>
    <title>Episode 1 &#8211; Caf&eacute;</title>
    <pubDate>Mon, 04 Mar 2024 10:00:00 GMT</pubDate>
    <media:content url="https://cdn.example.com/ep1.m4a" type="audio/x-m4a"/>
  </item>
  <item><title>Text only, nothing to download</title></item>
  <item><title>Episode 2 again</title><enclosure url="https://cdn.example.com/ep2.mp3?x=1&amp;y=2"/></item>
</channel>
</rss>"#;
        let feed = parse(xml).unwrap();
        assert_eq!(feed.title.as_deref(), Some("Science & Things"));
        assert_eq!(
            feed.episodes,
            [
                Episode {
                    title: "Episode 2: Rock & Roll".into(),
                    url: "https://cdn.example.com/ep2.mp3?x=1&y=2".into(),
                    guid: Some("ep-2".into()),
                    mime: Some("audio/mpeg".into()),
                    date: Some(PubDate { seconds: 36000, ..date(2024, 3, 5) }),
                    length: Some(123),
                },
                Episode {
                    title: "Episode 1 \u{2013} Café".into(),
                    url: "https://cdn.example.com/ep1.m4a".into(),
                    guid: None,
                    mime: Some("audio/x-m4a".into()),
                    date: Some(PubDate { seconds: 36000, ..date(2024, 3, 4) }),
                    length: None,
                },
            ]
        );
    }

    #[test]
    fn reads_an_atom_feed() {
        let xml = r#"<feed xmlns="http://www.w3.org/2005/Atom">
  <title>Atom Cast</title>
  <entry>
    <title>First</title>
    <updated>2024-06-02T00:00:00Z</updated>
    <published>2024-06-01T08:00:00Z</published>
    <link rel="alternate" href="https://example.com/first"/>
    <link rel="enclosure" type="audio/ogg" href="https://example.com/first.ogg"/>
  </entry>
</feed>"#;
        let feed = parse(xml).unwrap();
        assert_eq!(feed.title.as_deref(), Some("Atom Cast"));
        assert_eq!(feed.episodes.len(), 1);
        assert_eq!(feed.episodes[0].url, "https://example.com/first.ogg");
        assert_eq!(feed.episodes[0].date, Some(PubDate { seconds: 28800, ..date(2024, 6, 1) }), "published wins");
    }

    #[test]
    fn what_is_inside_an_episodes_image_or_source_isnt_about_it() {
        let rss = r#"<rss><channel><title>S</title><item><title>Real</title><image><title>Image</title></image>
<media:group><media:content url="https://e.com/a.mp3" type="audio/mpeg"/></media:group></item></channel></rss>"#;
        let feed = parse(rss).unwrap();
        assert_eq!(feed.episodes[0].title, "Real");
        assert_eq!(feed.episodes[0].url, "https://e.com/a.mp3", "files are found at any depth");

        let atom = r#"<feed><title>S</title><entry>
<source><id>feed</id><title>Source</title><published>2020-01-01T00:00:00Z</published></source>
<id>entry</id><title>Real</title><published>2024-03-05T08:00:00Z</published>
<link rel="enclosure" href="https://e.com/a.mp3"/></entry></feed>"#;
        let episode = &parse(atom).unwrap().episodes[0];
        assert_eq!((episode.title.as_str(), episode.guid.as_deref()), ("Real", Some("entry")));
        assert_eq!(episode.date.map(PubDate::iso).as_deref(), Some("2024-03-05"));
    }

    #[test]
    fn an_ampersand_on_its_own_loses_nothing() {
        let xml = r#"<rss><channel><title>Q&A</title>
<item><title>Q & A &amp; more, AT&T</title><enclosure url="https://e.com/a.mp3?x=1&y=2&amp;z=&#51;&copy=4" length="5"/></item>
</channel></rss>"#;
        let feed = parse(xml).unwrap();
        assert_eq!(feed.title.as_deref(), Some("Q&A"));
        assert_eq!(feed.episodes[0].title, "Q & A & more, AT&T");
        assert_eq!(feed.episodes[0].url, "https://e.com/a.mp3?x=1&y=2&z=3&copy=4");
        assert_eq!(feed.episodes[0].length, Some(5));
    }

    #[test]
    fn reads_text_that_isnt_utf_8() {
        let latin = b"<?xml version='1.0' encoding='ISO-8859-1'?><a>Caf\xe9</a>";
        assert!(decode(latin, None).ends_with("<a>Café</a>"));
        assert!(decode(latin, Some("utf-8")).ends_with("<a>Café</a>"), "the file knows better than its server");
        assert_eq!(decode(b"<a>Caf\xe9</a>", Some("windows-1252")), "<a>Café</a>");
        assert_eq!(decode(b"<a>Caf\xe9</a>", None), "<a>Caf\u{fffd}</a>");
        let mistaken = "<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><a>Café</a>";
        assert_eq!(decode(mistaken.as_bytes(), None), mistaken, "UTF-8, whatever it says");
        assert_eq!(decode("\u{feff}<a>é</a>".as_bytes(), None), "<a>é</a>");
        let wide: Vec<u8> = "<a>é</a>".encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert_eq!(decode(&wide, None), "<a>é</a>");
        assert_eq!(decode(&[&[0xff, 0xfe], &wide[..]].concat(), None), "<a>é</a>");
    }

    #[test]
    fn refuses_a_web_page() {
        assert!(parse("<html><body>Not a feed</body></html>").is_err());
    }
}

#[cfg(test)]
mod network_tests {
    /// Reaches the internet, so only run when asked: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn reads_a_real_feed_over_https() {
        let feed = super::fetch("https://feeds.npr.org/510289/podcast.xml").unwrap();
        assert!(feed.title.is_some());
        assert!(!feed.episodes.is_empty());
        assert!(feed.episodes.iter().all(|e| e.date.is_some()), "every episode has a date");
        println!(
            "{:?}: {} episodes, newest {:?}",
            feed.title,
            feed.episodes.len(),
            feed.episodes[0].date.map(|d| d.iso())
        );
    }
}
