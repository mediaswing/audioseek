//! Reading an OPML file: the podcasts it lists, each with its feed's address.
//! Podcast apps export their subscriptions this way, as `<outline>` elements
//! with an `xmlUrl` attribute, sometimes grouped inside other outlines.

use std::path::Path;

use anyhow::{Context, bail};
use quick_xml::events::{BytesStart, Event};

use crate::i18n::t;

/// One podcast from the OPML file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Podcast {
    /// The name the OPML file gives it, or the feed's address if it gives none.
    pub title: String,
    pub feed_url: String,
}

/// The largest OPML file read. Even thousands of podcasts are well under this.
const MAX_OPML_BYTES: u64 = 20 * 1024 * 1024;

pub fn read(path: &Path) -> anyhow::Result<Vec<Podcast>> {
    let size =
        std::fs::metadata(path).with_context(|| t!("error-path-not-opened", path = path.display().to_string()))?.len();
    if size > MAX_OPML_BYTES {
        bail!(t!("error-opml-too-large", path = path.display().to_string()));
    }
    let bytes = std::fs::read(path).with_context(|| t!("error-path-not-read", path = path.display().to_string()))?;
    let podcasts = parse(&crate::feed::decode(&bytes, None))?;
    if podcasts.is_empty() {
        bail!(t!("error-opml-empty", path = path.display().to_string()));
    }
    Ok(podcasts)
}

/// The podcasts in an OPML document, in its order, each feed once.
pub fn parse(xml: &str) -> anyhow::Result<Vec<Podcast>> {
    let mut reader = crate::feed::xml_reader(xml);
    let mut podcasts: Vec<Podcast> = Vec::new();
    let mut seen_opml = false;
    loop {
        match reader.read_event().with_context(|| t!("error-opml-invalid"))? {
            Event::Start(e) | Event::Empty(e) => {
                let name = e.local_name();
                if name.as_ref().eq_ignore_ascii_case("opml") {
                    seen_opml = true;
                } else if name.as_ref().eq_ignore_ascii_case("outline")
                    && let Some(podcast) = outline(&e)
                    && !podcasts.iter().any(|p| p.feed_url == podcast.feed_url)
                {
                    podcasts.push(podcast);
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !seen_opml {
        bail!(t!("error-not-opml"));
    }
    Ok(podcasts)
}

/// The podcast an `<outline>` stands for, if it has a feed address.
fn outline(e: &BytesStart) -> Option<Podcast> {
    let mut feed_url = None;
    let mut title = None;
    let mut text = None;
    for attr in e.attributes().flatten() {
        let Some(value) = crate::feed::attribute_value(&attr) else { continue };
        let value = value.trim().to_owned();
        if value.is_empty() {
            continue;
        }
        match attr.key.local_name().as_ref() {
            // Some apps write it in other cases.
            k if k.eq_ignore_ascii_case("xmlurl") => feed_url = Some(value),
            "title" => title = Some(value),
            "text" => text = Some(value),
            _ => {}
        }
    }
    let feed_url = feed_url?;
    let title = title.or(text).unwrap_or_else(|| feed_url.clone());
    Some(Podcast { title, feed_url })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_feeds_in_groups_and_skips_repeats() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<opml version="2.0">
  <head><title>Subscriptions</title></head>
  <body>
    <outline text="News">
      <outline type="rss" text="Daily &amp; Weekly" xmlUrl="https://example.com/daily.xml"/>
      <outline type="rss" text="Ignored text" title="Science Hour" xmlUrl="https://example.com/science.rss"></outline>
    </outline>
    <outline type="rss" xmlurl="https://example.com/untitled"/>
    <outline type="rss" text="Again" xmlUrl="https://example.com/daily.xml"/>
    <outline text="No feed here"/>
  </body>
</opml>"#;
        let podcasts = parse(xml).unwrap();
        assert_eq!(
            podcasts,
            [
                Podcast { title: "Daily & Weekly".into(), feed_url: "https://example.com/daily.xml".into() },
                Podcast { title: "Science Hour".into(), feed_url: "https://example.com/science.rss".into() },
                Podcast {
                    title: "https://example.com/untitled".into(),
                    feed_url: "https://example.com/untitled".into()
                },
            ]
        );
    }

    #[test]
    fn a_feed_address_with_an_ampersand_on_its_own_is_kept() {
        let podcasts =
            parse(r#"<opml><body><outline text="Q & A" xmlUrl="https://e.com/f?a=1&b=2"/></body></opml>"#).unwrap();
        assert_eq!(podcasts, [Podcast { title: "Q & A".into(), feed_url: "https://e.com/f?a=1&b=2".into() }]);
    }

    #[test]
    fn reads_a_file_that_isnt_utf_8() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("latin.opml");
        let xml = b"<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><opml><body><outline text=\"Caf\xe9\" xmlUrl=\"https://e.com/f\"/></body></opml>";
        std::fs::write(&path, xml).unwrap();
        assert_eq!(read(&path).unwrap()[0].title, "Café");
    }

    #[test]
    fn refuses_what_isnt_opml() {
        assert!(parse("<rss><channel/></rss>").is_err());
        assert!(parse("not xml <<<").is_err());
    }

    #[test]
    fn reports_an_opml_file_without_feeds() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("empty.opml");
        std::fs::write(&path, "\u{feff}<opml><body><outline text=\"Folder\"/></body></opml>").unwrap();
        let error = read(&path).unwrap_err().to_string();
        assert!(error.ends_with("lists no podcast feeds"), "{error}");
    }
}
