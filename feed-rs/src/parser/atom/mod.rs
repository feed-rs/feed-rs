use crate::model::LinkTarget::CommentsFeed;
use crate::model::{Category, Content, Entry, Feed, FeedType, Generator, Image, Link, Person, Text};
use crate::parser::util;
use crate::parser::util::if_some_then;
use crate::parser::{ParseErrorKind, ParseFeedError, ParseFeedResult};
use crate::parser::{Parser, common};
use crate::xml::{Element, NS};
use mediatype::{MediaTypeBuf, names};
use std::io::BufRead;

#[cfg(test)]
mod tests;

/// Parses an Atom feed into our model
pub(crate) fn parse_feed<R: BufRead>(parser: &Parser, root: Element<R>) -> ParseFeedResult<Feed> {
    let mut feed = Feed::new(FeedType::Atom);

    // Extract top-level info
    feed.language = handle_language_attr(&root);

    for child in root.children() {
        let child = child?;
        match child.ns_and_tag() {
            (NS::Atom, "id") => if_some_then(child.content_as_text(), |id| feed.id = id),

            (NS::Atom, "title") => feed.title = handle_text(child)?,

            (NS::Atom, "updated") => if_some_then(child.content_as_text(), |text| feed.updated = parser.parse_timestamp(&text)),

            (NS::Atom, "author") => if_some_then(handle_person("author", child)?, |person| feed.authors.push(person)),

            (NS::Atom, "link") => if_some_then(handle_link(child), |link| feed.links.push(link)),

            (NS::Atom, "category") => if_some_then(handle_category(child), |category| feed.categories.push(category)),

            (NS::Atom, "contributor") => if_some_then(handle_person("contributor", child)?, |person| feed.contributors.push(person)),

            (NS::Atom, "generator") => feed.generator = handle_generator(child),

            (NS::Atom, "icon") => feed.icon = handle_image(child),

            (NS::Atom, "logo") => feed.logo = handle_image(child),

            (NS::Atom, "rights") => feed.rights = handle_text(child)?,

            (NS::Atom, "subtitle") => feed.description = handle_text(child)?,

            (NS::Atom, "entry") => if_some_then(handle_entry(parser, child)?, |entry| feed.entries.push(entry)),

            // Nothing required for unknown elements
            _ => {}
        }
    }

    Ok(feed)
}

/// Parses an Atom entry into our model
///
/// Note that the entry is wrapped in an empty Feed to keep the API consistent
pub(crate) fn parse_entry<R: BufRead>(parser: &Parser, root: Element<R>) -> ParseFeedResult<Feed> {
    let mut feed = Feed::new(FeedType::Atom);

    if_some_then(handle_entry(parser, root)?, |entry| feed.entries.push(entry));

    Ok(feed)
}

// Handles "xml:base" as an attribute (e.g. in Atom feeds)
fn handle_base_attr<R: BufRead>(element: &Element<R>) -> Option<String> {
    element.attr_value("xml:base")
}

// Handles an Atom <category>
fn handle_category<R: BufRead>(element: Element<R>) -> Option<Category> {
    // Always need a term
    if let Some(term) = element.attr_value("term") {
        let mut category = Category::new(&term);

        for attr in element.attributes {
            match attr.name.as_str() {
                "scheme" => category.scheme = Some(attr.value.clone()),
                "label" => category.label = Some(attr.value.clone()),

                // Nothing required for unknown attributes
                _ => {}
            }
        }

        Some(category)
    } else {
        // A missing category isn't fatal
        None
    }
}

// Handles an Atom <content> element
fn handle_content<R: BufRead>(element: Element<R>) -> ParseFeedResult<Option<Content>> {
    // Extract the content type so we can parse the body
    let content_type = element.attr_value("type");

    // The specification states that if the "src" attribute is present, atom:content MUST be empty.
    // But in reality, feeds supply both so we just ignore that case and build a Content element from whatever is present.
    let mut content = Content::default();

    // Process the "src" attribute if present
    if let Some(src) = element.attr_value("src") {
        // If the "src" attribute is present, the "type" attribute SHOULD be provided and MUST be a MIME media type, rather than "text", "html", or "xhtml".
        let mime = match &content_type {
            Some(ct) => ct.parse::<MediaTypeBuf>().map_err(|_| {
                ParseFeedError::ParseError(ParseErrorKind::UnknownMimeType {
                    position: element.buffer_pos,
                    mime: ct.into(),
                })
            })?,
            None => {
                // According to the spec the content type only SHOULD be provided.
                // Unfortunately `Content` has media type as required. So we treat a missing type as text/html as that is probably the most common. Not to mention that `body` will be `None` so we are just providing a content type for nothing.
                MediaTypeBuf::new(names::TEXT, names::HTML)
            }
        };

        // Emit the link
        content.content_type = mime;
        content.src = Some(Link {
            href: src,
            target: None,
            rel: None,
            media_type: content_type.clone(),
            href_lang: None,
            title: None,
            length: None,
        });
    }

    // From https://www.rfc-editor.org/info/rfc4287/#section-4.1.3.1,
    // If neither the type attribute nor the src attribute is provided, Atom Processors MUST behave as though the type attribute were present with a value of "text"
    let content_type = content_type.or(Some("text/plain".into()));

    // We try to follow what consumers are expecting rather than what we might receive as data or what is specifically detailed in the specification since
    // Atom content needs to be returned to parser clients in the same way as other feeds (e.g. RSS2).
    // For reference, this is taken from https://www.rfc-editor.org/info/rfc4287/#section-4.1.3.3
    match content_type {
        // From the specification:
        //   1. If the value of "type" is "text", the content of atom:content MUST NOT contain child elements.
        //   2. If the value of "type" is "html", the content of atom:content MUST NOT contain child elements and SHOULD be suitable for handling as HTML
        //   5. If the value of "type" begins with "text/" (case-insensitive), the content of atom:content MUST NOT contain child elements.
        //
        // But of course we have feeds, and other formats (RSS2) that include elements so we need to detect escaped tags and unescape them
        Some(ct) if ct == "text" || ct == "html" || ct.starts_with("text/") => {
            if let Some(mut text) = element.content_with_text_escaped() {
                // At this point we potentially have markup

                // If the string contains an escaped "<" character along with ">", we need to escape it as the expectation from clients is that the data is safe to treat as plain text
                if let Some(open_ndx) = text.find("&lt;") {
                    if let Some(close_ndx) = text.find('>') {
                        if close_ndx > open_ndx {
                            if let Ok(unescaped) = quick_xml::escape::unescape(&text) {
                                text = unescaped.into();
                            }
                        }
                    }
                }

                // Try to parse the existing content type
                let ct = match ct.as_str() {
                    "html" => "text/html",
                    "text" => "text/plain",
                    _ => &ct,
                };
                let mime = ct.parse::<MediaTypeBuf>().unwrap_or_else(|_| MediaTypeBuf::new(names::TEXT, names::PLAIN));

                content.body = Some(text);
                content.content_type = mime;
            }
        }

        // From the specification:
        //   3. If the value of "type" is "xhtml", the content of atom:content MUST be a single XHTML div element [XHTML] and SHOULD be suitable for handling as XHTML.
        //      The XHTML div element itself MUST NOT be considered part of the content.
        //   4. If the value of "type" is an XML media type [RFC3023] or ends with "+xml" or "/xml" (case insensitive), the content of atom:content MAY include child elements
        //      and SHOULD be suitable for handling as the indicated media type.
        //
        // In both cases, the content under the element is expected to be an XML document and the parser will return it in its original form.
        // For the xhtml case, the parser will unwrap the <div> element if it exists (since some feeds will of course not include the div)
        Some(ct) if ct == "xhtml" || ct.ends_with("+xml") || ct.ends_with("/xml") => {
            // Read the XML tree
            if let Some(mut xml) = element.content_with_text_escaped() {
                // If this is xhtml
                let mime;
                if ct == "xhtml" {
                    // Emit the XHTML mime type
                    mime = MediaTypeBuf::new(names::APPLICATION, names::XHTML);

                    // Unwrap the <div> element if it exists
                    xml = unwrap_xhtml(xml);
                } else {
                    // Emit the mime type from this element
                    mime = ct.parse::<MediaTypeBuf>().map_err(|_| {
                        ParseFeedError::ParseError(ParseErrorKind::UnknownMimeType {
                            position: element.buffer_pos,
                            mime: ct,
                        })
                    })?;
                }

                content.body = Some(xml);
                content.content_type = mime;
            }
        }

        // Spec: 6. For all other values of "type", the content of atom:content MUST be a valid Base64 encoding, as described in [RFC3548], section 3.
        Some(ct) => {
            if let Ok(mime) = ct.parse::<MediaTypeBuf>() {
                if let Some(body) = element.content_as_text() {
                    content.body = Some(body);
                    content.content_type = mime;
                }
            } else {
                return Err(ParseFeedError::ParseError(ParseErrorKind::UnknownMimeType {
                    position: element.buffer_pos,
                    mime: ct,
                }));
            }
        }

        // This should be unreachable since we mapped it above to the default
        None => {}
    }

    // Trim whitespace and map empty fields to None
    if let Some(body) = content.body {
        let trimmed = body.trim();
        if trimmed.is_empty() {
            content.body = None;
        } else {
            content.body = Some(trimmed.to_string());
        }
    }

    // We need either a link or body in order for this to be considered present
    Ok(if content.body.is_none() && content.src.is_none() {
        None
    } else {
        Some(content)
    })
}

// Handles an Atom <entry>
fn handle_entry<R: BufRead>(parser: &Parser, element: Element<R>) -> ParseFeedResult<Option<Entry>> {
    // Note we have started a new MediaRSS entry scope
    parser.mediarss.entry_begin();

    // Parse the entry
    let mut entry = Entry::default();
    for child in element.children() {
        let child = child?;
        match child.ns_and_tag() {
            // Extract the fields from the spec
            (NS::Atom, "id") => if_some_then(child.content_as_text(), |id| entry.id = id),

            (NS::Atom, "title") => entry.title = handle_text(child)?,

            (NS::Atom, "updated") => if_some_then(child.content_as_text(), |text| entry.updated = parser.parse_timestamp(&text)),

            (NS::Atom, "author") => if_some_then(handle_person("author", child)?, |person| entry.authors.push(person)),

            (NS::Atom, "content") => {
                entry.base = handle_base_attr(&child);
                entry.language = handle_language_attr(&child);
                entry.content = handle_content(child)?;
            }

            (NS::Atom, "link") => if_some_then(handle_link(child), |link| entry.links.push(link)),

            (NS::Atom, "summary") => entry.summary = handle_text(child)?,

            (NS::Atom, "category") => if_some_then(handle_category(child), |category| entry.categories.push(category)),

            (NS::Atom, "contributor") => if_some_then(handle_person("contributor", child)?, |person| entry.contributors.push(person)),

            // Some feeds have "pubDate" instead of "published"
            (NS::Atom, "published") | (NS::Atom, "pubDate") => if_some_then(child.content_as_text(), |text| entry.published = parser.parse_timestamp(&text)),

            (NS::Atom, "rights") => entry.rights = handle_text(child)?,

            // According to https://validator.w3.org/feed/docs/warning/CommentRSS.html we need to support both
            (NS::WellFormedWebComments, "commentRss") | (NS::WellFormedWebComments, "commentRSS") => {
                if_some_then(common::handle_link(Some(CommentsFeed), child), |link| entry.links.push(link))
            }

            // Handle MediaRSS elements
            (NS::MediaRSS, _) => parser.mediarss.handle_entry_mediarss_element(child)?,

            // Nothing required for unknown elements
            _ => {}
        }
    }

    // Handle completion of an entry, potentially emitting media objects if we've found them along the way
    parser.mediarss.entry_end(&mut entry);

    Ok(Some(entry))
}

// Handles an Atom <generator>
fn handle_generator<R: BufRead>(element: Element<R>) -> Option<Generator> {
    element.content_as_text().map(|content| {
        let mut generator = Generator::new(&content);

        for attr in element.attributes {
            match attr.name.as_str() {
                "uri" => generator.uri = Some(attr.value.clone()),
                "version" => generator.version = Some(attr.value.clone()),
                // Nothing required for unknown attributes
                _ => {}
            }
        }

        generator
    })
}

// Handles an Atom <icon> or <logo>
fn handle_image<R: BufRead>(element: Element<R>) -> Option<Image> {
    element
        .content_as_text()
        .map(|raw_uri| {
            util::parse_uri(&raw_uri, element.xml_base.as_ref())
                .map(|parsed| parsed.to_string())
                .unwrap_or(raw_uri)
        })
        .map(Image::new)
}

// Handles "xml:lang" as an attribute (e.g. in Atom feeds)
fn handle_language_attr<R: BufRead>(element: &Element<R>) -> Option<String> {
    element.attr_value("xml:lang")
}

// Handles an Atom <link>
pub(crate) fn handle_link<R: BufRead>(element: Element<R>) -> Option<Link> {
    // Always need an href
    element.attr_value("href").map(|href| {
        let mut link = Link::new(href, element.xml_base.as_ref());

        for attr in element.attributes {
            match attr.name.as_str() {
                "rel" => link.rel = Some(attr.value.clone()),
                "type" => link.media_type = Some(attr.value.clone()),
                "hreflang" => link.href_lang = Some(attr.value.clone()),
                "title" => link.title = Some(attr.value.clone()),
                "length" => link.length = attr.value.parse::<u64>().ok(),

                // Nothing required for unrecognised attributes
                _ => {}
            }
        }

        // Default "rel" to "alternate" if not set
        if link.rel.is_none() {
            link.rel = Some(String::from("alternate"));
        }

        link
    })
}

// Handles an Atom <author> or <contributor>
fn handle_person<R: BufRead>(role: &str, element: Element<R>) -> ParseFeedResult<Option<Person>> {
    let mut maybe_name = None;
    let mut maybe_uri = None;
    let mut maybe_email = None;
    for child in element.children() {
        let child = child?;
        let tag_name = child.name.as_str();
        let child_text = child.content_as_text();
        match (tag_name, child_text) {
            // Extract the fields from the spec
            ("name", Some(name)) => maybe_name = Some(name),
            ("uri", uri) => maybe_uri = uri,
            ("email", email) => maybe_email = email,

            // Nothing required for unknown elements
            _ => {}
        }
    }

    // Need either a name or an email
    let person = if maybe_name.is_some() || maybe_email.is_some() {
        let mut person = Person::empty();
        person.name = maybe_name;
        person.email = maybe_email;
        person.role = Some(role.into());
        person.uri = maybe_uri;
        Some(person)
    } else {
        None
    };

    Ok(person)
}

// Directly handles an Atom <title>, <summary>, <rights> or <subtitle> element
pub(crate) fn handle_text<R: BufRead>(element: Element<R>) -> ParseFeedResult<Option<Text>> {
    // Find type, defaulting to "text" if not present
    let type_attr = element.attributes.iter().find(|a| &a.name == "type").map_or("text", |a| a.value.as_str());

    let position = element.buffer_pos;
    match type_attr {
        // Per https://www.rfc-editor.org/info/rfc4287/#section-3.1.1.1 , "text" type content is escaped, but we return it as literal markup given the prevalence of RSS content with markup in these fields
        // and we want to treat it the same across feed types
        "text" => Ok(element.content_as_literal_markup()?.map(|s| {
            let mut text = Text::new(s);
            text.content_type = MediaTypeBuf::new(names::TEXT, names::PLAIN);
            text
        })),
        // Per https://www.rfc-editor.org/info/rfc4287/#section-3.1.1.2, "html" content must be escaped too, but the same rationale applies as above for "text"
        "html" | "text/html" => Ok(element.content_as_literal_markup()?.map(|s| {
            let mut text = Text::new(s);
            text.content_type = MediaTypeBuf::new(names::TEXT, names::HTML);
            text
        })),
        // Per https://www.rfc-editor.org/info/rfc4287/#section-3.1.1.3, "xhtml" content is represented as literal markup
        "xhtml" => {
            Ok(element.content_as_literal_markup()?.map(|s| {
                // The Atom standard states that xhtml content should be wrapped in a <div> so if its present, we unwrap it
                let s = unwrap_xhtml(s);

                let mut text = Text::new(s);
                text.content_type = MediaTypeBuf::new(names::APPLICATION, names::XHTML);
                text
            }))
        }

        // Unknown content type
        _ => Err(ParseFeedError::ParseError(ParseErrorKind::UnknownMimeType {
            position,
            mime: type_attr.into(),
        })),
    }
}

// Unwrap xhtml content if it is contained within a <div> element
//
// Note that the content may not be valid XML (e.g. mismatched tags), and given the sanitise feature is optional, we can't just parse and serialise.
// So we clean this up with string manipulation instead.
// needing to do this by manipulating the string
fn unwrap_xhtml(content: String) -> String {
    // If the content is not wrapped in a <div> element, there is nothing to do
    let trimmed = content.trim();
    if !trimmed.starts_with("<div") {
        return content;
    }

    // Find the end of the div opening tag
    if let Some(end_open_tag) = trimmed.find('>') {
        let remainder: String = trimmed.chars().skip(end_open_tag + 1).collect();
        return remainder.strip_suffix("</div>").unwrap_or(&remainder).to_string();
    }

    // We couldn't identify a wrapping div so just return the original content
    content
}
