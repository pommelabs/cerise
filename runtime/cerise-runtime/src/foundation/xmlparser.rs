//! `NSXMLParser`: an event-driven XML parser that tells its delegate about
//! each element, run of text, CDATA section, comment and processing
//! instruction in document order, as Apple documents.
//!
//! The document is read with quick-xml; namespaces are resolved here, so
//! that with `shouldProcessNamespaces` the delegate gets local names and
//! namespace URIs, and without it the qualified names and nil URIs, as
//! Foundation does. Adjacent text and entity references arrive as one
//! `parser:foundCharacters:`. External entities aren't resolved.

use cerise_abi::{HostFn, Machine, Result};

use super::{props, string};
use crate::objc::{self, Class, Id};

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

const ERROR_DOMAIN: &str = "NSXMLParserErrorDomain";
/// `NSXMLParserInternalError`, `NSXMLParserUndeclaredEntityError`,
/// `NSXMLParserGTRequiredError`, `NSXMLParserTagNameMismatchError`,
/// `NSXMLParserPrematureDocumentEndError` and
/// `NSXMLParserDelegateAbortedParseError`.
const ERR_INTERNAL: i64 = 1;
const ERR_EMPTY_DOCUMENT: i64 = 4;
const ERR_UNDECLARED_ENTITY: i64 = 26;
const ERR_TAG_MISMATCH: i64 = 76;
const ERR_PREMATURE_END: i64 = 5;
const ERR_ABORTED: i64 = 512;

/// What the parser found, in document order.
#[derive(Debug, PartialEq)]
pub(crate) enum XmlEvent {
    Start {
        /// The qualified name, `prefix:local`.
        qname: String,
        attributes: Vec<(String, String)>,
        /// Namespace declarations this element makes: prefix ("" for the
        /// default) and URI.
        declares: Vec<(String, String)>,
    },
    End {
        qname: String,
    },
    Characters(String),
    CData(Vec<u8>),
    Comment(String),
    Instruction {
        target: String,
        data: String,
    },
    /// The parse failed: an `NSXMLParserError` code and the line and
    /// column it failed at.
    Error {
        code: i64,
        line: i64,
        column: i64,
        message: String,
    },
}

fn entity(name: &str) -> Option<String> {
    let c = match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        _ => {
            let n = name.strip_prefix('#')?;
            let v = match n.strip_prefix(['x', 'X']) {
                Some(h) => u32::from_str_radix(h, 16).ok()?,
                None => n.parse().ok()?,
            };
            char::from_u32(v)?
        }
    };
    Some(c.to_string())
}

/// The line and column (from 1) of byte `at` in `text`.
fn position(text: &str, at: usize) -> (i64, i64) {
    let before = &text[..at.min(text.len())];
    let line = before.matches('\n').count() as i64 + 1;
    let column = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) as i64 + 1;
    (line, column)
}

/// Reads `text` into events. An error is the last event.
pub(crate) fn events(text: &str) -> Vec<XmlEvent> {
    use quick_xml::events::Event;
    let mut reader = quick_xml::Reader::from_str(text);
    {
        let c = reader.config_mut();
        c.trim_text(false);
        c.expand_empty_elements = true;
        c.check_end_names = true;
    }
    let mut out = Vec::new();
    let mut pending = String::new();
    let mut open = 0usize;
    let mut seen_root = false;
    let flush = |pending: &mut String, out: &mut Vec<XmlEvent>| {
        if !pending.is_empty() {
            out.push(XmlEvent::Characters(std::mem::take(pending)));
        }
    };
    loop {
        let at = reader.buffer_position() as usize;
        let fail = |code: i64, message: String, out: &mut Vec<XmlEvent>| {
            let (line, column) = position(text, at);
            out.push(XmlEvent::Error {
                code,
                line,
                column,
                message,
            });
        };
        let event = match reader.read_event() {
            Ok(e) => e,
            Err(e) => {
                flush(&mut pending, &mut out);
                let code = match &e {
                    quick_xml::Error::IllFormed(
                        quick_xml::errors::IllFormedError::MismatchedEndTag { .. }
                        | quick_xml::errors::IllFormedError::UnmatchedEndTag(_),
                    ) => ERR_TAG_MISMATCH,
                    _ => ERR_INTERNAL,
                };
                fail(code, e.to_string(), &mut out);
                return out;
            }
        };
        match event {
            Event::Start(e) => {
                flush(&mut pending, &mut out);
                let qname = e.name().as_ref().to_string();
                let mut attributes = Vec::new();
                let mut declares = Vec::new();
                for a in e.attributes().flatten() {
                    let key = a.key.as_ref().to_string();
                    let value = a
                        .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                        .map(|v| v.into_owned())
                        .unwrap_or_else(|_| a.value.to_string());
                    if key == "xmlns" {
                        declares.push((String::new(), value));
                    } else if let Some(p) = key.strip_prefix("xmlns:") {
                        declares.push((p.to_string(), value));
                    } else {
                        attributes.push((key, value));
                    }
                }
                open += 1;
                seen_root = true;
                out.push(XmlEvent::Start {
                    qname,
                    attributes,
                    declares,
                });
            }
            Event::End(e) => {
                flush(&mut pending, &mut out);
                open = open.saturating_sub(1);
                out.push(XmlEvent::End {
                    qname: e.name().as_ref().to_string(),
                });
            }
            Event::Text(t) => {
                if open > 0 {
                    pending.push_str(&t.xml10_content());
                }
            }
            Event::GeneralRef(r) => {
                let name = r.into_inner().into_owned();
                match entity(&name) {
                    Some(s) => {
                        if open > 0 {
                            pending.push_str(&s);
                        }
                    }
                    None => {
                        flush(&mut pending, &mut out);
                        fail(
                            ERR_UNDECLARED_ENTITY,
                            format!("Entity '{name}' not defined"),
                            &mut out,
                        );
                        return out;
                    }
                }
            }
            Event::CData(c) => {
                flush(&mut pending, &mut out);
                out.push(XmlEvent::CData(c.into_inner().into_owned().into_bytes()));
            }
            Event::Comment(c) => {
                flush(&mut pending, &mut out);
                out.push(XmlEvent::Comment(c.xml10_content().into_owned()));
            }
            Event::PI(p) => {
                flush(&mut pending, &mut out);
                let raw = p.into_inner().into_owned();
                let (target, data) = match raw.split_once(char::is_whitespace) {
                    Some((t, d)) => (t.to_string(), d.trim_start().to_string()),
                    None => (raw, String::new()),
                };
                out.push(XmlEvent::Instruction { target, data });
            }
            Event::Empty(_) | Event::Decl(_) | Event::DocType(_) => {}
            Event::Eof => {
                flush(&mut pending, &mut out);
                if !seen_root {
                    fail(ERR_EMPTY_DOCUMENT, "Document is empty".into(), &mut out);
                } else if open > 0 {
                    fail(ERR_PREMATURE_END, "Premature end of data".into(), &mut out);
                }
                return out;
            }
        }
    }
}

/// The namespaces in scope: prefix to URI, innermost last.
#[derive(Default)]
struct Scopes(Vec<Vec<(String, String)>>);

impl Scopes {
    fn resolve(&self, prefix: &str) -> Option<&str> {
        self.0
            .iter()
            .rev()
            .flat_map(|s| s.iter())
            .find(|(p, _)| p == prefix)
            .map(|(_, u)| u.as_str())
    }
}

fn split(qname: &str) -> (&str, &str) {
    qname.split_once(':').unwrap_or(("", qname))
}

fn aborted(parser: Id) -> bool {
    props::get(parser, "_aborted") != 0
}

/// `-[NSXMLParser parse]`: tells the delegate what the document holds.
fn parse(m: &mut dyn Machine) -> Result<()> {
    let parser = m.x(0);
    let data = props::get(parser, "_data");
    let bytes = if data != 0 {
        super::data::bytes(m, data)?
    } else {
        Vec::new()
    };
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let delegate = props::get(parser, "delegate");
    let namespaces = props::get(parser, "shouldProcessNamespaces") != 0;
    let report_prefixes = props::get(parser, "shouldReportNamespacePrefixes") != 0;
    props::set_raw(parser, "_aborted", 0);
    let mut scopes = Scopes::default();
    let mut started = false;
    let mut error: Option<(i64, String)> = None;
    let send = |m: &mut dyn Machine, sel: &str, args: &[Id]| -> Result<()> {
        let mut all = vec![parser];
        all.extend_from_slice(args);
        objc::send_if_responds(m, delegate, sel, &all)?;
        Ok(())
    };
    for e in events(&text) {
        if aborted(parser) {
            break;
        }
        if !started && !matches!(e, XmlEvent::Error { .. }) {
            started = true;
            send(m, "parserDidStartDocument:", &[])?;
        }
        match e {
            XmlEvent::Start {
                qname,
                attributes,
                declares,
            } => {
                if report_prefixes && namespaces {
                    for (p, u) in &declares {
                        send(
                            m,
                            "parser:didStartMappingPrefix:toURI:",
                            &[string(p), string(u)],
                        )?;
                    }
                }
                scopes.0.push(declares);
                let mut entries = Vec::new();
                for (k, v) in &attributes {
                    let key = if namespaces { split(k).1 } else { k.as_str() };
                    entries.push((string(key), string(v)));
                }
                let attrs = super::collections::dictionary(m, &entries)?;
                let (name, uri, q) = if namespaces {
                    let (prefix, local) = split(&qname);
                    let uri = scopes.resolve(prefix).map_or(0, string);
                    (string(local), uri, string(&qname))
                } else {
                    (string(&qname), 0, 0)
                };
                send(
                    m,
                    "parser:didStartElement:namespaceURI:qualifiedName:attributes:",
                    &[name, uri, q, attrs],
                )?;
            }
            XmlEvent::End { qname } => {
                let (name, uri, q) = if namespaces {
                    let (prefix, local) = split(&qname);
                    let uri = scopes.resolve(prefix).map_or(0, string);
                    (string(local), uri, string(&qname))
                } else {
                    (string(&qname), 0, 0)
                };
                send(
                    m,
                    "parser:didEndElement:namespaceURI:qualifiedName:",
                    &[name, uri, q],
                )?;
                if let Some(declared) = scopes.0.pop() {
                    if report_prefixes && namespaces {
                        for (p, _) in declared {
                            send(m, "parser:didEndMappingPrefix:", &[string(&p)])?;
                        }
                    }
                }
            }
            XmlEvent::Characters(s) => send(m, "parser:foundCharacters:", &[string(&s)])?,
            XmlEvent::CData(b) => {
                if objc::responds_to(delegate, objc::sel("parser:foundCDATA:")) {
                    send(m, "parser:foundCDATA:", &[super::data::data(&b)])?;
                } else {
                    let s = String::from_utf8_lossy(&b).into_owned();
                    send(m, "parser:foundCharacters:", &[string(&s)])?;
                }
            }
            XmlEvent::Comment(s) => send(m, "parser:foundComment:", &[string(&s)])?,
            XmlEvent::Instruction { target, data } => send(
                m,
                "parser:foundProcessingInstructionWithTarget:data:",
                &[string(&target), string(&data)],
            )?,
            XmlEvent::Error {
                code,
                line,
                column,
                message,
            } => {
                props::set_raw(parser, "lineNumber", line as u64);
                props::set_raw(parser, "columnNumber", column as u64);
                error = Some((code, message));
            }
        }
    }
    if aborted(parser) {
        error = Some((ERR_ABORTED, "The delegate aborted the parse.".into()));
    }
    match error {
        Some((code, message)) => {
            let e = super::error::error(m, ERROR_DOMAIN, code, Some(&message))?;
            props::set_object(m, parser, "parserError", e)?;
            send(m, "parser:parseErrorOccurred:", &[e])?;
            ret(m, 0)
        }
        None => {
            props::set_object(m, parser, "parserError", 0)?;
            send(m, "parserDidEndDocument:", &[])?;
            ret(m, 1)
        }
    }
}

pub(crate) fn setup(nsobject: Class) {
    let cls = objc::class_named("NSXMLParser")
        .unwrap_or_else(|| objc::define_class("NSXMLParser", Some(nsobject), true));
    props::objects(cls, &["_data", "parserError"]);
    props::scalars(
        cls,
        &[
            // Weak, as Foundation's is.
            ("delegate", 0),
            ("shouldProcessNamespaces", 0),
            ("shouldReportNamespacePrefixes", 0),
            ("shouldResolveExternalEntities", 0),
            // NSXMLParserResolveExternalEntitiesNever.
            ("externalEntityResolvingPolicy", 0),
            ("lineNumber", 0),
            ("columnNumber", 0),
        ],
    );
    let methods: &[(&str, HostFn)] = &[
        ("initWithData:", |m| {
            let (obj, d) = (m.x(0), m.x(2));
            if d == 0 {
                objc::release(m, obj)?;
                return ret(m, 0);
            }
            let copy = objc::send(m, d, "copy", &[])?;
            props::set_object(m, obj, "_data", copy)?;
            objc::release(m, copy)?;
            ret(m, obj)
        }),
        ("initWithContentsOfURL:", |m| {
            let (obj, u) = (m.x(0), m.x(2));
            let cls = objc::class_named("NSData").unwrap_or(0);
            let d = if u != 0 {
                objc::send(m, cls, "dataWithContentsOfURL:", &[u])?
            } else {
                0
            };
            if d == 0 {
                objc::release(m, obj)?;
                return ret(m, 0);
            }
            props::set_object(m, obj, "_data", d)?;
            ret(m, obj)
        }),
        ("parse", parse),
        ("abortParsing", |m| {
            props::set_raw(m.x(0), "_aborted", 1);
            Ok(())
        }),
        ("publicID", |m| ret(m, 0)),
        ("systemID", |m| ret(m, 0)),
        ("allowedExternalEntityURLs", |m| ret(m, 0)),
        ("setAllowedExternalEntityURLs:", |_| Ok(())),
    ];
    for &(sel, f) in methods {
        objc::add_method(cls, sel, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_elements_text_and_entities_in_order() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<OpenSearchDescription xmlns="http://a9.com/-/spec/opensearch/1.1/" xmlns:moz="http://www.mozilla.org/2006/browser/search/">
<ShortName>Fish &amp; Chips &#x2014; &#65;</ShortName>
<Url type="text/html" template="https://example.com/?q={searchTerms}&amp;x=1"/>
<moz:Note><![CDATA[<raw>]]></moz:Note>
<!-- note --><?pi some data?>
</OpenSearchDescription>"#;
        let ev = events(xml);
        assert!(matches!(&ev[0], XmlEvent::Start { qname, declares, .. }
            if qname == "OpenSearchDescription" && declares.len() == 2));
        assert!(ev.contains(&XmlEvent::Characters("Fish & Chips \u{2014} A".into())));
        assert!(ev
            .iter()
            .any(|e| matches!(e, XmlEvent::Start { qname, attributes, .. }
            if qname == "Url" && attributes.contains(&(
                "template".into(),
                "https://example.com/?q={searchTerms}&x=1".into()
            )))));
        assert!(ev.contains(&XmlEvent::End {
            qname: "Url".into()
        }));
        assert!(ev.contains(&XmlEvent::CData(b"<raw>".to_vec())));
        assert!(ev.contains(&XmlEvent::Comment(" note ".into())));
        assert!(ev.contains(&XmlEvent::Instruction {
            target: "pi".into(),
            data: "some data".into()
        }));
        assert_eq!(
            ev.last(),
            Some(&XmlEvent::End {
                qname: "OpenSearchDescription".into()
            })
        );
    }

    #[test]
    fn reports_errors_with_their_codes() {
        let last = |s: &str| match events(s).pop() {
            Some(XmlEvent::Error { code, line, .. }) => (code, line),
            other => panic!("{other:?}"),
        };
        assert_eq!(last("<a><b></a>").0, ERR_TAG_MISMATCH);
        assert_eq!(last("<a>&nope;</a>").0, ERR_UNDECLARED_ENTITY);
        assert_eq!(last("<a>\n<b>").0, ERR_PREMATURE_END);
        assert_eq!(last("").0, ERR_EMPTY_DOCUMENT);
    }
}
