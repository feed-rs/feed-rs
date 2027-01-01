use std::time::Duration;

use assert_json_diff::assert_json_eq;
use mediatype::{MediaType, names};
use url::Url;

use crate::model::*;
use crate::parser;
use crate::parser::tests::zoned_utc;
use crate::parser::util;
use crate::util::test;

// Basic example from various sources (Wikipedia etc).
#[test]
fn test_example_1() {
    // Parse the feed
    let test_data = test::fixture_as_string("rss2/rss_2.0_example_1.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    // Expected feed
    let expected = Feed::new(FeedType::RSS2)
        .id(actual.id.as_ref()) // not present in the test data
        .title(Text::new("RSS Title".into()))
        .description(Text::new("This is an example of an RSS feed".into()))
        .link(Link::new("http://www.example.com/main.html", None))
        .updated_parsed("Mon, 06 Sep 2010 00:01:00 +0000")
        .published("Sun, 06 Sep 2009 16:20:00 +0000")
        .ttl(1800)
        .entry(
            Entry::default()
                .title(Text::new("Example entry".into()))
                .summary(Text::html("Here is some text containing an interesting description.".into()))
                .link(Link::new("http://www.example.com/blog/post/1", None))
                .id("7bd204c6-1655-4c27-aeee-53f933c5395f")
                .published("Sun, 06 Sep 2009 16:20:00 +0000")
                .updated_parsed("Sun, 06 Sep 2009 16:20:00 +0000"),
        ); // copy from feed

    // Check
    assert_eq!(actual, expected);
}

// More detailed feed from NASA
#[test]
fn test_example_2() {
    // Parse the feed
    let test_data = test::fixture_as_string("rss2/rss_2.0_example_2.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    // Expected feed
    let expected: Feed = Feed::new(FeedType::RSS2)
        .id(actual.id.as_ref())             // not present in the test data
        .updated(actual.updated.clone())    // not present in the test data
        .title(Text::new("NASA Breaking News".into()))
        .description(Text::new("A RSS news feed containing the latest NASA news articles and press releases.".into()))
        .link(Link::new("http://www.nasa.gov/", None))
        .link(Link::new("http://www.nasa.gov/rss/dyn/breaking_news.rss", None)
            .rel("self"))
        .language("en-us")
        .contributor(Person::parse("jim.wilson@nasa.gov").role("managingEditor"))
        .contributor(Person::parse("brian.dunbar@nasa.gov").role("webMaster"))
        .entry(Entry::default()
            .title(Text::new("NASA Television to Broadcast Space Station Departure of Cygnus Cargo Ship".into()))
            .link(Link::new("http://www.nasa.gov/press-release/nasa-television-to-broadcast-space-station-departure-of-cygnus-cargo-ship", None))
            .summary(Text::html(r#"More than three months after delivering several tons of supplies and scientific experiments to
                the International Space Station, Northrop Grumman’s Cygnus cargo spacecraft, the SS Roger Chaffee, will
                depart the orbiting laboratory Tuesday, Aug. 6.
            "#.to_owned()))
            .id("http://www.nasa.gov/press-release/nasa-television-to-broadcast-space-station-departure-of-cygnus-cargo-ship")
            .published("Thu, 01 Aug 2019 16:15 EDT")
            .updated_parsed("Thu, 01 Aug 2019 16:15 EDT")
            .media(MediaObject::new(MediaObjectSource::RSS)
                .content(MediaContent::new()
                    .url("http://www.nasa.gov/sites/default/files/styles/1x1_cardfeed/public/thumbnails/image/47616261882_4bb534d293_k.jpg?itok=Djjjs81t")
                    .content_type("image/jpeg")
                    .size(892854))));

    // Check
    assert_eq!(actual, expected);
}

// News feed from the New Yorker
#[test]
fn test_example_3() {
    // Parse the feed
    let test_data = test::fixture_as_string("rss2/rss_2.0_example_3.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    // Expected feed
    let expected = Feed::new(FeedType::RSS2)
        .id(actual.id.as_ref())     // not present in the test data
        .title(Text::new("News, Politics, Opinion, Commentary, and Analysis".into()))
        .description(Text::new("In-depth reporting, commentary on breaking news, political analysis, and opinion from The New\n            Yorker.".into()))
        .link(Link::new("https://www.newyorker.com/news", None))
        .link(Link::new("https://www.newyorker.com/feed/news/rss", None)
            .rel("self")
            .media_type("application/atom+xml"))
        .rights(Text::new("© Condé Nast 2019".into()))
        .language("en")
        .updated_parsed("Tue, 06 Aug 2019 10:46:05 +0000")
        .entry(Entry::default()
            .title(Text::new("How a Historian Uncovered Ronald Reagan’s Racist Remarks to Richard Nixon".into()))
            .link(Link::new("https://www.newyorker.com/news/q-and-a/how-a-historian-uncovered-ronald-reagans-racist-remarks-to-richard-nixon", None))
            .id("5d420f3abfe6c20008d5eaad")
            .author(Person::parse("Isaac Chotiner").role("creator"))
            .summary(Text::html("Isaac Chotiner talks with the historian Tim Naftali, who published the text and audio of a\n                taped call, from 1971, in which Reagan described the African delegates to the U.N. in luridly racist\n                terms.\n            ".into()))
            .category(Category::new("News / Q. & A."))
            .published("Fri, 02 Aug 2019 15:35:34 +0000")
            .updated_parsed("Fri, 02 Aug 2019 15:35:34 +0000")
            .media(MediaObject::new(MediaObjectSource::MediaRSS).thumbnail(MediaThumbnail::new(Image::new("https://media.newyorker.com/photos/5d4211a4ba8a9c0009a57cfd/master/pass/Chotiner-ReaganRacismNaftali-3.jpg".into()).height(1819).width(2560))))
        );

    // Check
    assert_json_eq!(actual, expected);
}

// Structured event data on earthquakes
#[test]
fn test_example_4() {
    // Parse the feed; note that the result with sanitization active differs from the expected,
    // so we will explicitly disable sanitization for this test.
    let test_data = test::fixture_as_string("rss2/rss_2.0_example_4.xml");
    let p = parser::Builder::new().sanitize_content(false).build();
    let actual = p.parse(test_data.as_bytes()).unwrap();

    // Expected feed
    let expected = Feed::new(FeedType::RSS2)
        .id(actual.id.as_ref())     // not present in the test data
        .title(Text::new("Earthquakes today".into()))
        .link(Link::new("http://www.earthquakenewstoday.com/feed/", None)
            .rel("self")
            .media_type("application/rss+xml"))
        .link(Link::new("http://www.earthquakenewstoday.com", None))
        .description(Text::new("Current and latest world earthquakes breaking news, activity and articles today".into()))
        .updated_parsed("Tue, 06 Aug 2019 05:01:15 +0000")
        .language("en-us")
        .generator(Generator::new("https://wordpress.org/?v=5.1.1"))
        .entry(Entry::default()
            .title(Text::new("Minor earthquake, 3.5 mag was detected near Aris in Greece".into()))
            .author(Person::parse("admin").role("creator"))
            .link(Link::new("http://www.earthquakenewstoday.com/2019/08/06/minor-earthquake-3-5-mag-was-detected-near-aris-in-greece/", None))
            .link(Link::new("http://www.earthquakenewstoday.com/2019/08/06/minor-earthquake-3-5-mag-was-detected-near-aris-in-greece/#respond", None).target(LinkTarget::Comments))
            .link(Link::new("http://www.earthquakenewstoday.com/2019/08/06/minor-earthquake-3-5-mag-was-detected-near-aris-in-greece/feed/", None).target(LinkTarget::CommentsFeed))
            .published("Tue, 06 Aug 2019 05:01:15 +0000")
            .category(Category::new("Earthquake breaking news"))
            .category(Category::new("Minor World Earthquakes Magnitude -3.9"))
            .category(Category::new("Spárti"))
            .id("http://www.earthquakenewstoday.com/2019/08/06/minor-earthquake-3-5-mag-was-detected-near-aris-in-greece/")
            .summary(Text::html("A minor earthquake magnitude 3.5 (ml/mb) strikes near Kalamáta, Trípoli, Pýrgos, Spárti, Filiatrá, Messíni, Greece on Tuesday.".into()))
            .content(Content::default()
                .body("<p><img class='size-full alignleft' title='Earthquake location 37.102S, 21.9072W' alt='Earthquake location 37.102S, 21.9072W' src='http://www.earthquakenewstoday.com/wp-content/uploads/35_20.jpg' width='146' height='146' />A minor earthquake with magnitude 3.5 (ml/mb) was detected on Tuesday, 8 kilometers (5 miles) from Aris in Greece.Exact location of event, depth 10 km, 21.9072&deg; East, 37.102&deg; North. </p>")
                .content_type("text/html"))
            .updated(actual.updated.clone()));

    // Check
    assert_eq!(actual, expected);
}

// Tech news from Ars Technica
#[test]
fn test_example_5() {
    // Parse the feed
    let test_data = test::fixture_as_string("rss2/rss_2.0_example_5.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    // Expected feed
    let expected = Feed::new(FeedType::RSS2)
        .id(actual.id.as_ref()) // not present in the test data
        .title(Text::new("Ars Technica".into()))
        .link(Link::new("https://arstechnica.com", None))
        .link(
            Link::new("http://feeds.arstechnica.com/arstechnica/index", None)
                .rel("self")
                .media_type("application/rss+xml"),
        )
        .link(Link::new("http://pubsubhubbub.appspot.com/", None).rel("hub"))
        .description(Text::new(
            "Serving the Technologist for more than a decade. IT news, reviews, and analysis.".into(),
        ))
        .updated_parsed("Tue, 06 Aug 2019 00:03:56 +0000")
        .language("en-us")
        .generator(Generator::new("https://wordpress.org/?v=4.8.3"))
        .logo(
            Image::new("https://cdn.arstechnica.net/wp-content/uploads/2016/10/cropped-ars-logo-512_480-32x32.png".into())
                .title("Ars Technica")
                .link("https://arstechnica.com")
                .width(32)
                .height(32),
        )
        .entry(
            Entry::default()
                .title(Text::new(
                    "Apple isn’t the most cash-rich company in the world anymore, but it doesn’t matter".into(),
                ))
                .link(Link::new("https://arstechnica.com/?p=1546121", None))
                .published("Mon, 05 Aug 2019 23:11:09 +0000")
                .updated_parsed("Mon, 05 Aug 2019 23:11:09 +0000")
                .category(Category::new("Tech"))
                .category(Category::new("alphabet"))
                .category(Category::new("apple"))
                .category(Category::new("google"))
                .id("https://arstechnica.com/?p=1546121")
                .author(Person::parse("Samuel Axon").role("creator"))
                .summary(Text::html("Alphabet has $117 billion in cash on hand.".into()))
                .content(
                    Content::default()
                        .body("Google co-founder Larry Page is now CEO of Alphabet.")
                        .content_type("text/html"),
                ),
        );

    // Check
    assert_eq!(actual, expected);
}

// Trailers from Apple (no UUID)
#[test]
fn test_example_6() {
    // Parse the feed; note that the result with sanitization active differs from the expected,
    // so we will explicitly disable sanitization for this test.
    let test_data = test::fixture_as_string("rss2/rss_2.0_example_6.xml");
    let p = parser::Builder::new().sanitize_content(false).build();
    let actual = p.parse(test_data.as_bytes()).unwrap();

    // Expected feed
    let expected = Feed::new(FeedType::RSS2)
        .id("b2ef47d837e6c0d9d757e14852e5bde")     // hash of the link
        .title(Text::new("Latest Movie Trailers".into()))
        .link(Link::new("https://trailers.apple.com/", None))
        .description(Text::new("Recently added Movie Trailers.".into()))
        .language("en-us")
        .updated_parsed("2020-02-07T15:30:28Z")
        .generator(Generator::new("Custom"))
        .rights(Text::new("2020 Apple Inc.".into()))
        .entry(Entry::default()
            .title(Text::new("Vitalina Varela - Trailer".into()))
            .link(Link::new("https://trailers.apple.com/trailers/independent/vitalina-varela", None))
            .summary(Text::html("A film of deeply concentrated beauty, acclaimed filmmaker Pedro Costa’s VITALINA VARELA stars nonprofessional actor Vitalina Varela in an extraordinary performance based on her own life. Vitalina plays a Cape Verdean woman who has travelled to Lisbon to reunite with her husband, after two decades of separation, only to arrive mere days after his funeral. Alone in a strange forbidding land, she perseveres and begins to establish a new life. Winner of the Golden Leopard for Best Film and Best Actress at the Locarno Film Festival, as well as an official selection of the Sundance Film Festival, VITALINA VARELA is a film of shadow and whisper, a profoundly moving and visually ravishing masterpiece.".into()))
            .content(Content::default()
                .body(r#"<span style="font-size: 16px; font-weight: 900; text-decoration: underline;">Vitalina Varela - Trailer</span>"#)
                .content_type("text/html"))
            .published("2020-02-06T08:00:00Z")
            .updated_parsed("2020-02-06T08:00:00Z")
            .id("73226f21f249d758bd97a1fac90897d2")); // hash of the link

    // Check
    assert_eq!(actual, expected);
}

#[test]
fn test_wirecutter() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_wirecutter.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    let entry = actual.entries.first().expect("sample feed has one entry");
    let category = entry.categories.first().expect("entry has one category");
    assert_eq!(category.term, "Uncategorized");

    let author = entry.authors.first().expect("entry has one author");
    assert_eq!(author.name, Some("James Austin".into()));
}

// Verify we can parse the example contained in the RSS 2.0 specification
#[test]
fn test_spec_1() {
    // Parse the feed; note that the result with sanitization active differs from the expected,
    // so we will explicitly disable sanitization for this test.
    let test_data = test::fixture_as_string("rss2/rss_2.0_spec_1.xml");
    let p = parser::Builder::new().sanitize_content(false).build();
    let actual = p.parse(test_data.as_bytes()).unwrap();

    // Expected feed
    let expected = Feed::new(FeedType::RSS2)
        .id(actual.id.as_ref()) // not present in the test data
        .title(Text::new("Scripting News".into()))
        .link(Link::new("http://www.scripting.com/", None))
        .description(Text::new("A weblog about scripting and stuff like that.".into()))
        .language("en-us")
        .rights(Text::new("Copyright 1997-2002 Dave Winer".into()))
        .updated_parsed("Mon, 30 Sep 2002 11:00:00 GMT")
        .generator(Generator::new("Radio UserLand v8.0.5"))
        .category(Category::new("1765").scheme("Syndic8"))
        .contributor(Person::parse("dave@userland.com").role("managingEditor"))
        .contributor(Person::parse("dave@userland.com").role("webMaster"))
        .ttl(40)
        .entry(
            Entry::default()
                .summary(Text::html(
                    r#"Joshua Allen: <a href="http://www.netcrucible.com/blog/2002/09/29.html#a243">Who
                loves namespaces?</a>
            "#
                    .to_owned(),
                ))
                .published("Sun, 29 Sep 2002 19:59:01 GMT")
                .updated_parsed("Sun, 29 Sep 2002 19:59:01 GMT")
                .id("http://scriptingnews.userland.com/backissues/2002/09/29#When:12:59:01PM"),
        ) // copy from feed
        .entry(
            Entry::default()
                .summary(Text::html(
                    r#"<a href="http://www.docuverse.com/blog/donpark/2002/09/29.html#a68">Don Park</a>:
                "It is too easy for engineer to anticipate too much and XML Namespace is a frequent host of
                over-anticipation."
            "#
                    .to_owned(),
                ))
                .published("Mon, 30 Sep 2002 01:52:02 GMT")
                .updated_parsed("Mon, 30 Sep 2002 01:52:02 GMT")
                .id("http://scriptingnews.userland.com/backissues/2002/09/29#When:6:52:02PM"),
        ); // copy from feed

    // Check
    assert_eq!(actual, expected);
}

// Verifies that an invalid XML document (e.g. truncated) fails to parse
#[test]
fn test_invalid_1() {
    // Parse the feed
    let test_data = test::fixture_as_string("rss2/rss_2.0_invalid_1.xml");
    let feed = parser::parse(test_data.as_bytes());
    assert!(feed.is_err());
}

// Verifies that we can handle non-UTF8 streams
#[test]
fn test_encoding_1() {
    let test_data = test::fixture_as_raw("rss2/rss_2.0_encoding_1.xml");
    let feed = parser::parse(test_data.as_slice()).unwrap();
    assert_eq!(feed.title.unwrap().content, "RSS Feed do Site Inovação Tecnológica");
}

// Verifies we extract the content:encoded element
#[test]
fn test_heated() {
    let test_data = test::fixture_as_raw("rss2/rss_2.0_heated.xml");
    let feed = parser::parse(test_data.as_slice()).unwrap();
    let content = &feed.entries[0].content.as_ref().unwrap();
    assert!(content.body.as_ref().unwrap().contains("I have some good news and some bad news"));
    assert_eq!(content.content_type, MediaType::new(names::TEXT, names::HTML));
}

// Check reported issue that RockPaperShotgun does not extract summary
#[test]
fn test_rockpapershotgun() {
    let test_data = test::fixture_as_raw("rss2/rss_2.0_rps.xml");
    let feed = parser::parse(test_data.as_slice()).unwrap();

    // Feed should have a description
    assert!(!feed.description.unwrap().content.is_empty());

    // Entry should too
    let entry = &feed.entries[0];
    assert!(!entry.summary.as_ref().unwrap().content.is_empty());
}

// Verifies that we can handle mixed MediaRSS and itunes/enclosure
#[test]
fn test_spiegel() {
    // Parse the feed; note that the result with sanitization active differs from the expected,
    // so we will explicitly disable sanitization for this test.
    let test_data = test::fixture_as_string("rss2/rss_2.0_spiegel.xml");
    let p = parser::Builder::new().sanitize_content(false).build();
    let actual = p.parse(test_data.as_bytes()).unwrap();

    // Expected feed
    let expected = Feed::new(FeedType::RSS2)
        .id(actual.id.as_ref()) // not present in the test data
        .language("de")
        .title(Text::new("SPIEGEL Update – Die Nachrichten".into()))
        .author(Person::parse("DER SPIEGEL").role("author"))
        .link(Link::new("https://www.omnycontent.com/d/playlist/5ac1e950-45c7-4eb7-87c0-aa0f018441b8/bb17ca27-51f4-4349-bc1e-abc00102c975/4c18e072-24d2-4d60-9a42-abc00102c97e/podcast.rss", None)
            .rel("self")
            .media_type("application/rss+xml"))
        .link(Link::new("https://www.omnycontent.com/d/playlist/5ac1e950-45c7-4eb7-87c0-aa0f018441b8/bb17ca27-51f4-4349-bc1e-abc00102c975/4c18e072-24d2-4d60-9a42-abc00102c97e/podcast.rss?page=2", None)
            .rel("next")
            .media_type("application/rss+xml"))
        .link(Link::new("https://www.omnycontent.com/d/playlist/5ac1e950-45c7-4eb7-87c0-aa0f018441b8/bb17ca27-51f4-4349-bc1e-abc00102c975/4c18e072-24d2-4d60-9a42-abc00102c97e/podcast.rss?page=1", None)
            .rel("first")
            .media_type("application/rss+xml"))
        .link(Link::new("https://www.omnycontent.com/d/playlist/5ac1e950-45c7-4eb7-87c0-aa0f018441b8/bb17ca27-51f4-4349-bc1e-abc00102c975/4c18e072-24d2-4d60-9a42-abc00102c97e/podcast.rss?page=7", None)
            .rel("last")
            .media_type("application/rss+xml"))
        .link(Link::new("https://www.spiegel.de/thema/spiegel-update/", None))
        .category(Category::new("News"))
        .contributor(Person::parse("SPIEGEL Update – Die Nachrichten").email("charlotte.meyer-hamme@spiegel.de").role("owner"))
        .description(Text::new("<p>Die wichtigsten Nachrichten des Tages &ndash; erg&auml;nzt um Meinungen und Empfehlungen aus der SPIEGEL-Redaktion. Wochentags aktualisieren wir morgens, mittags und abends unsere Meldungen. Am Wochenende blicken wir zur&uuml;ck auf die vergangene Woche &ndash; und erkl&auml;ren, was in der n&auml;chsten Woche wichtig wird.</p>".into()))
        .rights(Text::new("2021 DER SPIEGEL GmbH & Co. KG".into()))
        .logo(Image::new("https://www.omnycontent.com/d/programs/5ac1e950-45c7-4eb7-87c0-aa0f018441b8/bb17ca27-51f4-4349-bc1e-abc00102c975/image.jpg?t=1589902935&size=Large".into())
            .title("SPIEGEL Update – Die Nachrichten")
            .link("https://www.spiegel.de/thema/spiegel-update/")
        )
        .entry(
            Entry::default()
                .title(Text::new("07.02. – die Wochenvorschau: Lockdown-Verlängerung, Kriegsverbrecher vor Gericht, Super Bowl, Karneval".into()))
                .content(Content::default().body(r#"Die wichtigsten Nachrichten aus der SPIEGEL-Redaktion. <br><br><p>See <a href="https://omnystudio.com/listener">omnystudio.com/listener</a> for privacy information.</p>"#).content_type("text/html"))
                .summary(Text::html("Die wichtigsten Nachrichten aus der SPIEGEL-Redaktion. \nSee omnystudio.com/listener for privacy information.".into()))
                .link(Link::new("https://omny.fm/shows/spiegel-update-die-nachrichten/07-02-die-wochenvorschau-lockdown-verl-ngerung-kri", None))
                .published("2021-02-06T23:01:00Z")
                .updated_parsed("2021-02-06T23:01:00Z")
                .id("c7e3cca2-665e-4bc4-bcac-acc6011b9fa2")
                // <enclosure>, media: and itunes: tags
                .media(MediaObject::new(MediaObjectSource::MediaRSS)
                    .title("07.02. – die Wochenvorschau: Lockdown-Verlängerung, Kriegsverbrecher vor Gericht, Super Bowl, Karneval ")
                    .description("Die wichtigsten Nachrichten aus der SPIEGEL-Redaktion. \nSee omnystudio.com/listener for privacy information.")
                    .credit("DER SPIEGEL")
                    .thumbnail(MediaThumbnail::new(Image::new("https://www.omnycontent.com/d/programs/5ac1e950-45c7-4eb7-87c0-aa0f018441b8/bb17ca27-51f4-4349-bc1e-abc00102c975/image.jpg?t=1589902935&size=Large".into())))
                    .content(MediaContent::new()
                        .url("https://omny.fm/shows/spiegel-update-die-nachrichten/07-02-die-wochenvorschau-lockdown-verl-ngerung-kri/embed")
                        .content_type("audio/mpeg")
                    )
                    .content(MediaContent::new()
                        .url("https://www.omnycontent.com/d/programs/5ac1e950-45c7-4eb7-87c0-aa0f018441b8/bb17ca27-51f4-4349-bc1e-abc00102c975/image.jpg?t=1589902935&size=Large")
                        .content_type("image/jpeg")
                    )
                    .content(MediaContent::new()
                        .url("https://traffic.omny.fm/d/clips/5ac1e950-45c7-4eb7-87c0-aa0f018441b8/bb17ca27-51f4-4349-bc1e-abc00102c975/c7e3cca2-665e-4bc4-bcac-acc6011b9fa2/audio.mp3?utm_source=Podcast&in_playlist=4c18e072-24d2-4d60-9a42-abc00102c97e&t=1612652510")
                        .content_type("audio/mpeg")
                        .size(2519606)
                    )
                    .duration(Duration::from_secs(312))
                )
        );

    // Check
    assert_eq!(actual, expected);
}

// Check that we ignore tags in unknown namespaces
// In the case of this feed, we ignore googleplay, and don't overwrite the RSS2 image
#[test]
fn test_spreaker_ignore_unknown_ns() {
    let test_data = test::fixture_as_raw("rss2/rss_2.0_spreaker.xml");
    let feed = parser::parse(test_data.as_slice()).unwrap();

    // Feed should have a logo
    assert!(feed.logo.is_some());
}

// Verifies that we can handle mixed MediaRSS and itunes/enclosure
#[test]
fn test_bbc() {
    // Parse the feed
    let test_data = test::fixture_as_string("rss2/rss_2.0_bbc.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    // Expected feed
    let expected = Feed::new(FeedType::RSS2)
        .id(actual.id.as_ref()) // not present in the test data
        .title(Text::new("In Our Time".into()))
        .link(Link::new("http://www.bbc.co.uk/programmes/b006qykl", None))
        .link(
            Link::new("http://www.bbc.co.uk/programmes/b006qykl/episodes/downloads.rss", None)
                .rel("self")
                .media_type("application/rss+xml"),
        )
        .category(Category::new("History"))
        .description(Text::new("Melvyn Bragg and guests discuss the history of ideas".into()))
        .author(Person::parse("BBC Radio 4").role("author"))
        .contributor(Person::parse("BBC").email("RadioMusic.Support@bbc.co.uk").role("owner"))
        .language("en")
        .logo(
            Image::new("http://ichef.bbci.co.uk/images/ic/3000x3000/p087hyhs.jpg".into())
                .title("In Our Time")
                .link("http://www.bbc.co.uk/programmes/b006qykl"),
        )
        .rights(Text::new("(C) BBC 2021".into()))
        .published("Thu, 25 Feb 2021 10:15:00 +0000")
        .entry(
            Entry::default()
                .title(Text::new("Marcus Aurelius".into()))
                .summary(Text::html("Melvyn Bragg and guests discuss...".into()))
                .published("Thu, 25 Feb 2021 10:15:00 +0000")
                .updated_parsed("Thu, 25 Feb 2021 10:15:00 +0000")
                .id("urn:bbc:podcast:m000sjxt")
                .link(Link::new("http://www.bbc.co.uk/programmes/m000sjxt", None))
                // <enclosure>,  media: and itunes: tags
                .media(
                    MediaObject::new(MediaObjectSource::MediaRSS)
                        .description("Melvyn Bragg and guests discuss the man who, according to Machiavelli...")
                        .duration(Duration::from_secs(3156))
                        .content(
                            MediaContent::new()
                                .url("http://open.live.bbc.co.uk/mediaselector/6/redir/version/2.0/mediaset/audio-nondrm-download/proto/http/vpid/p097wt5b.mp3")
                                .size(50496000)
                                .content_type("audio/mpeg")
                                .duration(Duration::from_secs(3156)),
                        )
                        .credit("BBC Radio 4"),
                ),
        );

    // Check
    assert_eq!(actual, expected);
}

// Verifies that we can handle mixed MediaRSS and itunes/enclosure
#[test]
fn test_ch9() {
    // Parse the feed; note that the result with sanitization active differs from the expected,
    // so we will explicitly disable sanitization for this test.
    let test_data = test::fixture_as_string("rss2/rss_2.0_ch9.xml");
    let p = parser::Builder::new().sanitize_content(false).build();
    let actual = p.parse(test_data.as_bytes()).unwrap();

    // Expected feed
    let expected = Feed::new(FeedType::RSS2)
        .id(actual.id.as_ref()) // not present in the test data
        .title(Text::new("Azure Friday (HD) - Channel 9".into()))
        .logo(
            Image::new("https://f.ch9.ms/thumbnail/4761e196-da48-4b41-abfe-e56e0509f04d.png".into())
                .title("Azure Friday (HD) - Channel 9")
                .link("https://s.ch9.ms/Shows/Azure-Friday"),
        )
        .description(Text::new(
            "Join Scott Hanselman, Donovan Brown, or Lara Rubbelke as they host the engineers who build Azure, demo it, answer questions, and share insights."
                .into(),
        ))
        .link(
            Link::new("https://s.ch9.ms/Shows/Azure-Friday/feed/mp4high", None)
                .rel("self")
                .media_type("application/rss+xml"),
        )
        .link(Link::new("https://s.ch9.ms/Shows/Azure-Friday", None))
        .category(Category::new("Technology"))
        .language("en")
        .published("Sat, 27 Feb 2021 06:55:01 GMT")
        .updated_parsed("Sat, 27 Feb 2021 06:55:01 GMT")
        .author(Person::parse("Microsoft").role("author"))
        .generator(Generator::new("Rev9"))
        .entry(
            Entry::default()
                .title(Text::new("Troubleshoot AKS cluster issues with AKS Diagnostics and AKS Periscope".into()))
                .summary(Text::html("<p>Yun Jung Choi shows Scott Hanselman...".into()))
                .link(Link::new(
                    "https://channel9.msdn.com/Shows/Azure-Friday/Troubleshoot-AKS-cluster-issues-with-AKS-Diagnostics-and-AKS-Periscope",
                    None,
                ))
                .link(
                    Link::new(
                        "https://channel9.msdn.com/Shows/Azure-Friday/Troubleshoot-AKS-cluster-issues-with-AKS-Diagnostics-and-AKS-Periscope/RSS",
                        None,
                    )
                    .target(LinkTarget::CommentsFeed),
                )
                .published("Fri, 26 Feb 2021 20:00:00 GMT")
                .updated_parsed("Fri, 26 Feb 2021 20:00:00 GMT")
                .id("https://channel9.msdn.com/Shows/Azure-Friday/Troubleshoot-AKS-cluster-issues-with-AKS-Diagnostics-and-AKS-Periscope")
                .author(Person::parse("Scott Hanselman, Rob Caron").role("creator"))
                .category(Category::new("Azure"))
                .category(Category::new("Kubernetes"))
                .category(Category::new("aft"))
                // <media:group>
                .media(
                    MediaObject::new(MediaObjectSource::MediaRSS)
                        .content(
                            MediaContent::new()
                                .url("https://rev9.blob.core.windows.net/mfupload/04b236b5-e824-4091-85d8-acd90155d4b0_20210124205102.mp4")
                                .duration(Duration::from_secs(867))
                                .size(1)
                                .content_type("video/mp4"),
                        )
                        .content(
                            MediaContent::new()
                                .url("https://sec.ch9.ms/ch9/075d/6e61e6c6-3890-4172-a617-fa0c4b38075d/azfr663.mp3")
                                .duration(Duration::from_secs(867))
                                .size(13878646)
                                .content_type("audio/mp3"),
                        )
                        .content(
                            MediaContent::new()
                                .url("https://sec.ch9.ms/ch9/075d/6e61e6c6-3890-4172-a617-fa0c4b38075d/azfr663.mp4")
                                .duration(Duration::from_secs(867))
                                .size(20450133)
                                .content_type("video/mp4"),
                        )
                        .content(
                            MediaContent::new()
                                .url("https://sec.ch9.ms/ch9/075d/6e61e6c6-3890-4172-a617-fa0c4b38075d/azfr663_high.mp4")
                                .duration(Duration::from_secs(867))
                                .size(126659374)
                                .content_type("video/mp4"),
                        )
                        .content(
                            MediaContent::new()
                                .url("https://sec.ch9.ms/ch9/075d/6e61e6c6-3890-4172-a617-fa0c4b38075d/azfr663_mid.mp4")
                                .duration(Duration::from_secs(867))
                                .size(49241848)
                                .content_type("video/mp4"),
                        )
                        .content(
                            MediaContent::new()
                                .url("https://www.youtube-nocookie.com/embed/E-XqYb88hUY?enablejsapi=1")
                                .duration(Duration::from_secs(867))
                                .size(1),
                        )
                        .thumbnail(MediaThumbnail::new(
                            Image::new("https://sec.ch9.ms/ch9/3724/8609074c-2b7b-41ae-9345-f49973543724/azfr663_100.jpg".into())
                                .width(100)
                                .height(56),
                        ))
                        .thumbnail(MediaThumbnail::new(
                            Image::new("https://sec.ch9.ms/ch9/3724/8609074c-2b7b-41ae-9345-f49973543724/azfr663_220.jpg".into())
                                .width(220)
                                .height(123),
                        ))
                        .duration(Duration::from_secs(867))
                        .description("Yun Jung Choi shows Scott Hanselman how to use AKS Diagnostics...")
                        .credit("Scott Hanselman, Rob Caron"),
                ),
        );

    // Check
    assert_eq!(actual, expected);
}

// Verifies that we handle relative URLs for links on the <content:encoded> element
#[test]
fn test_relurl_1() {
    // This example feed uses the xml:base standard so we don't need to pass the source URI
    let test_data = test::fixture_as_string("rss2/rss_2.0_relurl_1.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    // Check the links in the feed
    let content = actual.entries[0].content.as_ref().unwrap();
    assert_eq!(
        content.src,
        Some(Link::new("https://insanity.industries/post/pareto-optimal-compression/", None))
    );
    let content = actual.entries[1].content.as_ref().unwrap();
    assert_eq!(
        content.src,
        Some(Link::new("https://insanity.industries/post/pacman-tracking-leftover-packages/", None))
    );
}

// Verifies that we handle relative URLs for links on the enclosure element
#[test]
fn test_relurl_2() {
    // This example feed does not use the xml:base standard so we test using a provided feed URI
    let test_data = test::fixture_as_string("rss2/rss_2.0_relurl_2.xml");
    let actual = parser::Builder::new()
        .base_uri(Some("http://example.com"))
        .build()
        .parse(test_data.as_bytes())
        .unwrap();

    // The link for the enclosure should be absolute
    let content = &actual.entries[0].media[0].content[0];
    assert_eq!(content.url, Url::parse("http://example.com/images/me/hackergotchi-simpler.png").ok());
}

// Verify that attributes containing escaped characters are decoded correctly
#[test]
fn test_escaped_attributes() {
    let test_data = test::fixture_as_raw("rss2/rss_2.0_reddit.xml");
    let feed = parser::parse(test_data.as_slice()).unwrap();

    assert_eq!(
        feed.links[0].href,
        "https://www.reddit.com/search.rss?q=site%3Akevincox.ca&restrict_sr=&sort=new&t=all"
    );
}

// Verify that valid XML with no whitespace separation is parsed correctly
#[test]
fn test_ghost_no_ws() {
    let test_data = test::fixture_as_raw("rss2/rss_2.0_ghost_1.xml");
    let feed = parser::parse(test_data.as_slice()).unwrap();

    // Entry should have content
    for entry in feed.entries {
        assert!(entry.content.is_some());
    }
}

// Verifies that we extract the 'content:encoded' element correctly from a variety of problematic feeds
#[test]
fn test_ghost_feeds() {
    let files = vec!["rss_2.0_ghost_2.xml", "rss_2.0_cloudflare.xml", "rss_2.0_element_io.xml"];
    for file in files {
        let test_data = test::fixture_as_string(&format!("rss2/{}", file));
        let actual = parser::parse(test_data.as_bytes()).unwrap();
        for entry in actual.entries {
            assert!(entry.content.is_some());
        }
    }
}

// Verifies that content is not set (as there is no enclosure in this case)
#[test]
fn test_matrix() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_matrix.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();
    let entry = actual.entries.first().expect("feed has 1 entry");

    // The content should not be present
    assert!(entry.content.is_none());
}

// Verifies we can handle an RFC1123 date in an RSS 2.0 feed
#[test]
fn test_rfc1123_ilgiornale() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_ilgiornale.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();
    let entry = actual.entries.first().expect("feed has 1 entry");

    // Should have the expected date
    assert_eq!(entry.published.as_ref().unwrap(), crate::parser::tests::zoned_utc(2022, 11, 15, 20, 15, 4));
}

// Verifies we can handle an RFC1123 date in an RSS 2.0 feed where the week day name is in a different language
#[test]
fn test_rfc1123_ilmessaggero() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_ilmessaggero.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();
    let entry = actual.entries.first().expect("feed has 1 entry");

    // Should have the expected date
    assert_eq!(entry.published.as_ref().unwrap(), crate::parser::tests::zoned_utc(2022, 11, 15, 23, 38, 15));
}

// Verifies we trim leading and trailing whitespace in text fields
// e.g. those with newlines before the CDATA
#[test]
fn test_trim_whitespace_text_nodes() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_nightvale.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    assert!(actual.description.unwrap().content.starts_with("<p>Twice-monthly community updates"));

    let entry = actual.entries.first().expect("feed has 1 entry");
    assert!(entry.summary.as_ref().unwrap().content.starts_with("<p>The University of What It Is"));

    let media = entry.media.first().expect("entry has 1 media item");
    assert!(media.description.as_ref().unwrap().content.starts_with("The University of What It Is"));
}

// Verifies we use DublinCore date as entry published date if present
#[test]
fn test_published_from_dc_date() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_dbengines.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();
    let entry = actual.entries.first().expect("feed has 1 entry");
    assert_eq!(entry.published.as_ref().unwrap(), crate::parser::tests::zoned_utc(2023, 1, 3, 15, 0, 0));
}

// Verifies that an custom parser is correctly called and can return a useful date
#[test]
fn test_custom_timestamp_parser() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_nbcny.xml");

    let actual = parser::Builder::new()
        .timestamp_parser(|text| {
            if text == "Sat, Dec 16 2023 02:02:33 PM" {
                util::parse_timestamp_lenient("Sat, 16 Dec 2023 19:02:33 UTC")
            } else {
                None
            }
        })
        .build()
        .parse(test_data.as_bytes())
        .unwrap();
    let entry = actual.entries.first().expect("feed has 1 entry");
    assert_eq!(entry.published.as_ref().unwrap(), crate::parser::tests::zoned_utc(2023, 12, 16, 19, 2, 33));
}

// Verifies we correctly extract subcategories from the iTunes NS
#[test]
fn test_subcategories() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_anchorfm.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    let category = &actual.categories[0];
    assert_eq!("Kids & Family", category.term.as_str());

    let subcat = &category.subcategories[0];
    assert_eq!("Parenting", subcat.term.as_str());
}

// Verifies that 'media:content' elements without a URL are parsed via the child media:player info
#[test]
fn test_media_content_player() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_vimeo_media.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    let entry = &actual.entries[0];
    let content_url = entry.media[0].content[0].url.as_ref().unwrap();
    assert_eq!("https://player.vimeo.com/video/1013595996?h=b1b80eff69", content_url.as_str());
}

// Verifies that a lone media:thumbnail element still results in a media object
// This was the behaviour in 2.4, and is commonly found in RSS feeds (e.g. BBCI and Yahoo).
#[test]
fn test_media_thumbnail_standalone_regression() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_bbci.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    assert!(!actual.entries.is_empty());
    for entry in actual.entries {
        let media_obj = &entry.media[0];
        assert_eq!(Some(MediaObjectSource::MediaRSS), media_obj.source);
        assert_eq!(media_obj.thumbnails.len(), 1);
        assert!(!media_obj.thumbnails[0].image.uri.is_empty());
        assert_eq!(media_obj.thumbnails[0].image.width, Some(240));
        assert_eq!(media_obj.thumbnails[0].image.height, Some(134));
    }
}

// Verifies that iTunes elements which only set a duration or image still result in a media object
// Regression test: 3.0 gave iTunes elements their own media object but dropped it unless it had a title, description, content,
// texts or transcripts, so an episode with just <itunes:duration> and <itunes:image> lost both (2.4 kept them).
#[test]
fn test_itunes_duration_and_image_without_title_regression() {
    let feed_with_items = |items: &str| {
        format!(
            r#"<?xml version="1.0"?><rss version="2.0" xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd">
            <channel><title>Podcast</title>{items}</channel></rss>"#
        )
    };
    let with_enclosure = r#"<item><guid>with-enclosure</guid><enclosure url="https://example.com/1.mp3" length="1" type="audio/mpeg"/>
        <itunes:duration>01:02:03</itunes:duration><itunes:image href="https://example.com/1.jpg"/></item>"#;
    let without_enclosure =
        r#"<item><guid>without-enclosure</guid><itunes:duration>01:02:03</itunes:duration><itunes:image href="https://example.com/2.jpg"/></item>"#;
    let actual = parser::parse(feed_with_items(&format!("{with_enclosure}{without_enclosure}")).as_bytes()).unwrap();

    for (entry, image_url) in actual.entries.iter().zip(["https://example.com/1.jpg", "https://example.com/2.jpg"]) {
        let itunes_media_obj = entry
            .media
            .iter()
            .find(|media_obj| media_obj.source == Some(MediaObjectSource::ITunes))
            .unwrap_or_else(|| panic!("entry {} has no iTunes media object: {:?}", entry.id, entry.media));
        assert_eq!(itunes_media_obj.duration, Some(Duration::from_secs(3723)));
        assert_eq!(itunes_media_obj.thumbnails.len(), 1);
        assert_eq!(itunes_media_obj.thumbnails[0].image.uri, image_url);
    }

    // The enclosure is still reported
    let enclosure_urls: Vec<String> = actual.entries[0]
        .media
        .iter()
        .flat_map(|media_obj| &media_obj.content)
        .filter_map(|content| content.url.as_ref().map(|url| url.to_string()))
        .collect();
    assert_eq!(enclosure_urls, ["https://example.com/1.mp3"]);
}

// Verifies we correctly extract iTunes season and episode objects
#[test]
fn test_itunes_episode_season() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_anchorfm.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();
    let media_obj = actual.entries.first().unwrap().media.first().unwrap();

    assert_eq!(media_obj.season, Some(Season { name: None, number: 1 }));
    assert_eq!(media_obj.episode, Some(Episode { display: None, number: 7.0 }));
}

// Verifies we correctly extract podcast namespace items
#[test]
fn test_podcast_items() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_transistorfm.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    // We should have merged the various media objects into a single entry
    assert_eq!(actual.entries.len(), 1);
    assert_eq!(actual.entries[0].media.len(), 1);
    let media_obj = &actual.entries[0].media[0];

    assert_eq!(media_obj.season, Some(Season { name: None, number: 5 }));
    assert_eq!(media_obj.episode, Some(Episode { display: None, number: 10.0 }));

    let mut expected_transcripts = Vec::new();
    for (extension, content_type, rel) in [
        (".vtt", "text/vtt", Some(String::from("captions"))),
        (".srt", "application/x-subrip", Some(String::from("captions"))),
        (".json", "application/json", Some(String::from("captions"))),
        (".txt", "text/plain", None),
        ("", "text/html", None),
    ] {
        expected_transcripts.push(Transcript {
            url: Url::parse(&format!("https://share.transistor.fm/s/59bf46b3/transcription{extension}")).unwrap(),
            content_type: content_type.parse().unwrap(),
            language: None,
            rel,
        });
    }

    assert_eq!(expected_transcripts.len(), media_obj.transcripts.len());
    for transcript in expected_transcripts {
        assert!(media_obj.transcripts.contains(&transcript))
    }

    let expected_people = [
        PodcastPerson {
            name: String::from("Adam Leventhal"),
            role: Role::Host,
            group: Group::Cast,
            img: Url::parse("https://img.transistor.fm/E-Msi0WvVNEZBkhzuCGyhA-guzdy1j2EPCN77Zw5MHQ/rs:fill:800:800:1/q:60/aHR0cHM6Ly9pbWct/dXBsb2FkLXByb2R1/Y3Rpb24udHJhbnNp/c3Rvci5mbS8yYjVl/NDY2NWFlOTNkODgz/MGQ5ZjYwZmFkMzdm/MmVmZC5wbmc.jpg").ok(),
            href: Url::parse("https://ahl.dtrace.org/").ok(),
        },
        PodcastPerson {
            name: String::from("Bryan Cantrill"),
            role: Role::Host,
            group: Group::Cast,
            img: Url::parse("https://img.transistor.fm/sWb5yGEyJ5R4qi71RQPaBKjJwST46egrouS4o49c7MA/rs:fill:800:800:1/q:60/aHR0cHM6Ly9pbWct/dXBsb2FkLXByb2R1/Y3Rpb24udHJhbnNp/c3Rvci5mbS8yNGMy/MTdhMzVjYjM4N2Y5/ODk0OTZjZmFlN2Uy/ZjE3MS5qcGc.jpg").ok(),
            href: Url::parse("http://dtrace.org/blogs/bmc").ok(),
        },
    ];

    assert_eq!(expected_people.len(), media_obj.people.len());
    for person in expected_people {
        assert!(media_obj.people.contains(&person));
    }
}

// Verifies that a podcast:person without a role is treated as a host
#[test]
fn test_podcast_person_without_role() {
    let source = r#"<?xml version="1.0" encoding="utf-8"?>
<rss version="2.0" xmlns:podcast="https://podcastindex.org/namespace/1.0">
  <channel>
    <title>Example Podcast</title>
    <podcast:person>Jane Doe</podcast:person>
    <item>
      <title>Example Episode</title>
      <podcast:transcript url="https://example.com/episode.vtt" type="text/vtt" />
      <podcast:person>Jane Doe</podcast:person>
    </item>
  </channel>
</rss>"#;
    let feed = parser::parse(source.as_bytes()).unwrap();

    let expected = [PodcastPerson {
        name: "Jane Doe".into(),
        role: Role::Host,
        group: Group::Cast,
        img: None,
        href: None,
    }];
    assert_eq!(expected, feed.people.as_slice());
    assert_eq!(expected, feed.entries[0].media[0].people.as_slice());
}

// Verify we handle MediaRSS objects correctly
#[test]
fn test_peertube_mediarss() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_peertube.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    // We should only have a single entry
    assert_eq!(1, actual.entries.len());
    let entry = &actual.entries[0];
    assert_eq!("Max schaukelt", entry.title.as_ref().unwrap().content);

    // This entry should only have a single Media RSS object
    assert_eq!(1, entry.media.len());
    let actual = &entry.media[0];

    // Optional Media RSS elements occur before and after the content, but all of them should be present on the media object we emit
    // We should also be copying higher-level elements (such as rating) on to each content item
    let expected = MediaObject::new(MediaObjectSource::MediaRSS)
        .community(MediaCommunity::new().statistics(Some(5), None))
        .content(
            MediaContent::new()
                .content_type("video/mp4")
                .height(2160)
                .size(26517343)
                .url("https://media.tube.tchncs.de/videos/e5ae90de-4f23-4795-bdf9-2a7f91fa49b5-2160.mp4")
                .duration(Duration::new(11, 0))
                .rating(MediaRating::new("nonadult".into()).urn("urn:simple")),
        )
        .content(
            MediaContent::new()
                .content_type("video/mp4")
                .height(1080)
                .size(7976897)
                .url("https://media.tube.tchncs.de/videos/428992cc-1ca0-46ad-9e97-97f9f7f6bec2-1080.mp4")
                .duration(Duration::new(11, 0))
                .rating(MediaRating::new("nonadult".into()).urn("urn:simple")),
        )
        .thumbnail(MediaThumbnail::new(
            Image::new("https://tube.tchncs.de/lazy-static/thumbnails/2145486d-b02a-443f-9ca7-0766c160c329.jpg".into())
                .height(1400)
                .width(1400),
        ))
        .title("Max schaukelt (media title)")
        .description("Max, das bunte Strickhorn, schaukelt mit einem hängenden Erdbeer-Fass. Backlink: https://plushies.social/@maxhorn/116387023010050899");
    assert_eq!(&expected, actual);
}

// Verify we handle feeds with missing schema versions (!)
#[test]
fn test_missing_rss_version() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_iprogrammer.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    // Don't need to check much, just that we can parse it into a valid graph
    assert_eq!(actual.entries[0].title, Some(Text::new("MotionDisco For Extreme LocoManipulation".into())));

    // Also check feeds that are missing their version attribute entirely
    let test_data = r#"<?xml version="1.0"?><rss><channel><title>A</title><item><title>a</title><link>https://a.example/1</link></item></channel></rss>"#;
    let actual = parser::parse(test_data.as_bytes()).unwrap();
    assert_eq!(actual.title, Some(Text::new("A".into())))
}

// Verify we extract comments links correctly
#[test]
fn test_docuverse_comments() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_docuverse_comments.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    // Verify we have both the standard comments link + the link to the feed
    let entry = &actual.entries[0];

    let comments_link = entry.links.iter().find(|link| link.target == Some(LinkTarget::Comments)).unwrap();
    assert_eq!(
        comments_link.href,
        "https://blog.docuverse.com/2017/07/23/using-herb-vaporizers-with-tobacco/#comments".to_string()
    );

    let comments_feed_link = entry.links.iter().find(|link| link.target == Some(LinkTarget::CommentsFeed)).unwrap();
    assert_eq!(
        comments_feed_link.href,
        "https://blog.docuverse.com/2017/07/23/using-herb-vaporizers-with-tobacco/feed/".to_string()
    );
}

// Test that we handle an author correctly with just a name + role from the schema
#[test]
fn test_w3_blog_author() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_w3_blog.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    // Verify the author is set correctly
    let entry = &actual.entries[0];
    let author = &entry.authors[0];
    assert_eq!(author.name, Some("Shawn Lawton Henry, W3C Web Accessibility Initiative (WAI) Director".into()));
    assert_eq!(author.role, Some("author".into()));
    assert_eq!(author.email, None);
    assert_eq!(author.uri, None);
}

// Test that we handle MDY format dates
#[test]
fn test_verdagon_broken_date_fmt() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_verdagon.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    // Verify the dates in the feed
    let entry0 = &actual.entries[0];
    assert_eq!(entry0.published, Some(crate::parser::tests::zoned_utc(2022, 11, 9, 14, 15, 0)));
    let entry1 = &actual.entries[1];
    assert_eq!(entry1.published, Some(crate::parser::tests::zoned_utc(2022, 10, 7, 14, 15, 0)));
}

// This feed uses the Atom namespace to represent standard RSS fields
#[test]
fn test_volpeon_hybrid_rss_atom() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_volpeon_hybrid.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    // We should have two links at the feed level
    assert_eq!(actual.links.len(), 2);
    assert_eq!(&actual.links[0], &Link::new("https://volpeon.ink/notebook/", None));
    assert_eq!(
        &actual.links[1],
        &Link::new("https://volpeon.ink/notebook/feed.rss", None)
            .rel("self")
            .media_type("application/rss+xml")
    );

    // And we should have extracted the updated date for the entries
    let entry0 = &actual.entries[0];
    assert_eq!(entry0.updated, Some(crate::parser::tests::zoned_utc(2025, 03, 29, 0, 0, 0)));
    let entry1 = &actual.entries[1];
    assert_eq!(entry1.updated, Some(crate::parser::tests::zoned_utc(2024, 7, 1, 0, 0, 0)));
}

// The channel accepts the same DublinCore and Atom dates as an item
#[test]
fn test_channel_dc_date_and_atom_updated() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_channel_dates.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    let published = Some(zoned_utc(2026, 10, 1, 8, 0, 0));
    let updated = Some(zoned_utc(2026, 10, 20, 9, 30, 0));
    assert_eq!(actual.entries[0].published, published);
    assert_eq!(actual.entries[0].updated, updated);
    assert_eq!(actual.published, published);
    assert_eq!(actual.updated, updated);
}

// Verifies we retain a valid date
#[test]
fn test_retain_valid_dates() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_retain_date.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    let channel_published = Some(zoned_utc(2013, 1, 1, 0, 0, 0));
    assert_eq!(actual.published, channel_published);

    let item_published = Some(zoned_utc(2023, 1, 3, 15, 0, 0));
    assert_eq!(actual.entries[0].published, item_published);
}

// An enclosure is kept when media:content lists another file, such as the author image WordPress adds
#[test]
fn test_enclosure_with_unrelated_media_content() {
    let test_data = r#"<rss version="2.0" xmlns:media="http://search.yahoo.com/mrss/"><channel><title>t</title><item>
        <title>Sunday sermon</title>
        <enclosure url="https://example.com/sunday.mp3" length="31457280" type="audio/mpeg" />
        <media:content url="https://example.com/avatar.jpg" medium="image" />
        </item></channel></rss>"#;
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    let urls: Vec<String> = actual.entries[0].media[0].content.iter().map(|c| c.url.as_ref().unwrap().to_string()).collect();
    assert_eq!(urls, vec!["https://example.com/avatar.jpg", "https://example.com/sunday.mp3"]);
}

// Regression test to ensure unescaped / literal markup is handled consistently
#[test]
fn test_unescaped_markup_regression_handling() {
    let test_data = test::fixture_as_string("rss2/rss_2.0_markup_handling_regression.xml");
    let actual = parser::parse(test_data.as_bytes()).unwrap();

    assert_eq!(actual.title.unwrap().content, "Channel <em>title</em> with markup");
    assert_eq!(
        actual.description.as_ref().unwrap().content.as_str(),
        "<p>Channel description starting with a child</p>"
    );

    let entry = &actual.entries[0];
    assert_eq!(entry.title.as_ref().unwrap().content, "Title with <b>markup</b> and a tail");
    assert_eq!(entry.summary.as_ref().unwrap().content, "<p>raw desc</p>");
    assert_eq!(
        entry.content.as_ref().unwrap().body.as_ref().unwrap(),
        "Lead text <p>then a child</p> and a tail\n            "
    );
}

// Validates that MediaRSS NPT attributes containing non-ASCII digits do not trigger a panic when parsed.
#[test]
fn test_media_npt_unicode_digits() {
    let source = r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:media="http://search.yahoo.com/mrss/" xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd">
    <channel>
        <title>Unicode NPT test</title>
        <link>http://example.org/</link>
        <description>MediaRSS NPT attributes with Arabic-Indic digits</description>
        <item>
            <title>Item 1</title>
            <media:text start="1:02:03.٣" end="٣.٤">hello</media:text>
            <media:thumbnail url="http://example.org/thumb.jpg" time="٣.٤"/>
            <itunes:duration>١:٠٢:٣</itunes:duration>
        </item>
    </channel>
</rss>"#;
    let feed = parser::parse(source.as_bytes()).unwrap();
    assert_eq!(1, feed.entries.len());
    let entry = &feed.entries[0];

    // The leading ASCII portion of "1:02:03.٣" still gives a valid start time, the rest is dropped
    let media_text = &entry.media[0].texts;
    assert_eq!(1, media_text.len());
    assert_eq!(Some(std::time::Duration::from_secs(3723)), media_text[0].start_time);
    assert_eq!(None, media_text[0].end_time);

    // The Arabic-Indic "time" attribute on the thumbnail is ignored
    assert_eq!(1, entry.media[0].thumbnails.len());
    assert_eq!(None, entry.media[0].thumbnails[0].time);

    // The Arabic-Indic itunes:duration is ignored (mapped onto the media object)
    assert!(entry.media.iter().all(|media_obj| media_obj.duration.is_none()));
}

// Regression test for https://github.com/feed-rs/feed-rs/issues/325
#[test]
fn test_empty_itunes_field() {
    let rss = br#"<?xml version="1.0" encoding="utf-8"?>
<rss version="2.0" xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd">
  <channel>
    <title>Example Podcast</title>
    <link>https://example.com/</link>
    <description>Example</description>
    <item>
      <title>Episode 1</title>
      <itunes:summary>
        <![CDATA[]]>
      </itunes:summary>
    </item>
  </channel>
</rss>"#;

    // Worked in 3.0.0; fails in 3.1.0 with ParseError(MissingContent { ..., reference: "text" })
    parser::parse(&rss[..]).unwrap();
}
