//! UniformTypeIdentifiers for Objective-C: `UTType` and its common types
//! (`UTTypeMovie` and the rest). Each type knows its identifier, the type
//! it conforms to, and its preferred filename extension and MIME type.
//! Looking up an identifier, extension or MIME type the table doesn't have
//! makes a dynamic type, as UniformTypeIdentifiers does.
//!
//! Sources: Apple's public UTType and UTCoreTypes documentation
//! (developer.apple.com/documentation/uniformtypeidentifiers), which lists
//! each type's identifier, conformance and tags.

use cerise_abi::{Machine, Result};

use crate::foundation::{self, props};
use crate::objc::{self, Id};

/// Symbol, identifier, the identifier it conforms to, preferred filename
/// extension, preferred MIME type.
const TYPES: &[(&str, &str, &str, &str, &str)] = &[
    ("_UTTypeItem", "public.item", "", "", ""),
    ("_UTTypeContent", "public.content", "", "", ""),
    (
        "_UTTypeCompositeContent",
        "public.composite-content",
        "public.content",
        "",
        "",
    ),
    (
        "_UTTypeData",
        "public.data",
        "public.item",
        "",
        "application/octet-stream",
    ),
    (
        "_UTTypeDirectory",
        "public.directory",
        "public.item",
        "",
        "",
    ),
    ("_UTTypeFolder", "public.folder", "public.directory", "", ""),
    ("_UTTypeVolume", "public.volume", "public.folder", "", ""),
    (
        "_UTTypePackage",
        "com.apple.package",
        "public.directory",
        "",
        "",
    ),
    (
        "_UTTypeBundle",
        "com.apple.bundle",
        "public.directory",
        "",
        "",
    ),
    (
        "_UTTypeApplication",
        "com.apple.application",
        "public.item",
        "",
        "",
    ),
    (
        "_UTTypeApplicationBundle",
        "com.apple.application-bundle",
        "com.apple.application",
        "app",
        "",
    ),
    (
        "_UTTypeSymbolicLink",
        "public.symlink",
        "public.item",
        "",
        "",
    ),
    (
        "_UTTypeAliasFile",
        "com.apple.alias-file",
        "public.data",
        "",
        "",
    ),
    ("_UTTypeURL", "public.url", "public.data", "", ""),
    ("_UTTypeFileURL", "public.file-url", "public.url", "", ""),
    (
        "_UTTypeText",
        "public.text",
        "public.data",
        "",
        "text/plain",
    ),
    (
        "_UTTypePlainText",
        "public.plain-text",
        "public.text",
        "txt",
        "text/plain",
    ),
    (
        "_UTTypeUTF8PlainText",
        "public.utf8-plain-text",
        "public.plain-text",
        "",
        "text/plain;charset=utf-8",
    ),
    (
        "_UTTypeUTF16PlainText",
        "public.utf16-plain-text",
        "public.plain-text",
        "",
        "text/plain;charset=utf-16",
    ),
    ("_UTTypeRTF", "public.rtf", "public.text", "rtf", "text/rtf"),
    (
        "_UTTypeHTML",
        "public.html",
        "public.text",
        "html",
        "text/html",
    ),
    (
        "_UTTypeXML",
        "public.xml",
        "public.text",
        "xml",
        "application/xml",
    ),
    (
        "_UTTypeSourceCode",
        "public.source-code",
        "public.plain-text",
        "",
        "",
    ),
    (
        "_UTTypeScript",
        "public.script",
        "public.source-code",
        "",
        "",
    ),
    (
        "_UTTypeJavaScript",
        "com.netscape.javascript-source",
        "public.script",
        "js",
        "text/javascript",
    ),
    (
        "_UTTypeShellScript",
        "public.shell-script",
        "public.script",
        "sh",
        "application/x-sh",
    ),
    (
        "_UTTypeSwiftSource",
        "public.swift-source",
        "public.source-code",
        "swift",
        "",
    ),
    (
        "_UTTypeJSON",
        "public.json",
        "public.text",
        "json",
        "application/json",
    ),
    (
        "_UTTypeCommaSeparatedText",
        "public.comma-separated-values-text",
        "public.text",
        "csv",
        "text/csv",
    ),
    (
        "_UTTypeYAML",
        "public.yaml",
        "public.text",
        "yaml",
        "application/x-yaml",
    ),
    (
        "_UTTypePropertyList",
        "com.apple.property-list",
        "public.data",
        "plist",
        "",
    ),
    ("_UTTypeImage", "public.image", "public.data", "", ""),
    (
        "_UTTypePNG",
        "public.png",
        "public.image",
        "png",
        "image/png",
    ),
    (
        "_UTTypeJPEG",
        "public.jpeg",
        "public.image",
        "jpeg",
        "image/jpeg",
    ),
    (
        "_UTTypeGIF",
        "com.compuserve.gif",
        "public.image",
        "gif",
        "image/gif",
    ),
    (
        "_UTTypeTIFF",
        "public.tiff",
        "public.image",
        "tiff",
        "image/tiff",
    ),
    (
        "_UTTypeHEIC",
        "public.heic",
        "public.heif-standard",
        "heic",
        "image/heic",
    ),
    (
        "_UTTypeHEIF",
        "public.heif",
        "public.heif-standard",
        "heif",
        "image/heif",
    ),
    (
        "_UTTypeBMP",
        "com.microsoft.bmp",
        "public.image",
        "bmp",
        "image/bmp",
    ),
    (
        "_UTTypeICO",
        "com.microsoft.ico",
        "public.image",
        "ico",
        "image/vnd.microsoft.icon",
    ),
    (
        "_UTTypeSVG",
        "public.svg-image",
        "public.image",
        "svg",
        "image/svg+xml",
    ),
    (
        "_UTTypeAudiovisualContent",
        "public.audiovisual-content",
        "public.data",
        "",
        "",
    ),
    (
        "_UTTypeMovie",
        "public.movie",
        "public.audiovisual-content",
        "",
        "",
    ),
    ("_UTTypeVideo", "public.video", "public.movie", "", ""),
    (
        "_UTTypeAudio",
        "public.audio",
        "public.audiovisual-content",
        "",
        "",
    ),
    (
        "_UTTypeMPEG4Movie",
        "public.mpeg-4",
        "public.movie",
        "mp4",
        "video/mp4",
    ),
    (
        "_UTTypeQuickTimeMovie",
        "com.apple.quicktime-movie",
        "public.movie",
        "mov",
        "video/quicktime",
    ),
    (
        "_UTTypeMPEG",
        "public.mpeg",
        "public.movie",
        "mpg",
        "video/mpeg",
    ),
    (
        "_UTTypeAVI",
        "public.avi",
        "public.movie",
        "avi",
        "video/avi",
    ),
    (
        "_UTTypeMP3",
        "public.mp3",
        "public.audio",
        "mp3",
        "audio/mpeg",
    ),
    (
        "_UTTypeMPEG4Audio",
        "public.mpeg-4-audio",
        "public.audio",
        "m4a",
        "audio/mp4",
    ),
    (
        "_UTTypeWAV",
        "com.microsoft.waveform-audio",
        "public.audio",
        "wav",
        "audio/vnd.wave",
    ),
    (
        "_UTTypeAIFF",
        "public.aiff-audio",
        "public.audio",
        "aiff",
        "audio/aiff",
    ),
    (
        "_UTTypePDF",
        "com.adobe.pdf",
        "public.data",
        "pdf",
        "application/pdf",
    ),
    ("_UTTypeArchive", "public.archive", "public.data", "", ""),
    (
        "_UTTypeZIP",
        "public.zip-archive",
        "public.archive",
        "zip",
        "application/zip",
    ),
    (
        "_UTTypeGZIP",
        "org.gnu.gnu-zip-archive",
        "public.archive",
        "gz",
        "application/x-gzip",
    ),
    ("_UTTypeFont", "public.font", "public.data", "", ""),
    (
        "_UTTypeExecutable",
        "public.executable",
        "public.item",
        "",
        "",
    ),
    (
        "_UTTypeUnixExecutable",
        "public.unix-executable",
        "public.executable",
        "",
        "",
    ),
    ("_UTTypeLog", "public.log", "public.plain-text", "log", ""),
    (
        "_UTTypeVCard",
        "public.vcard",
        "public.text",
        "vcf",
        "text/vcard",
    ),
    (
        "_UTTypeCalendarEvent",
        "public.calendar-event",
        "public.item",
        "",
        "",
    ),
    ("_UTTypeDatabase", "public.database", "public.item", "", ""),
    (
        "_UTTypeSpreadsheet",
        "public.spreadsheet",
        "public.content",
        "",
        "",
    ),
    (
        "_UTTypePresentation",
        "public.presentation",
        "public.content",
        "",
        "",
    ),
];

crate::process_local! {
    /// The types made so far, by identifier: the table's and dynamic ones.
    static MADE: std::sync::Mutex<std::collections::HashMap<String, Id>> =
        std::sync::Mutex::new(std::collections::HashMap::new());
}

fn entry(
    identifier: &str,
) -> Option<&'static (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
)> {
    TYPES.iter().find(|t| t.1 == identifier)
}

/// The type with an identifier, made once and kept.
fn type_for(identifier: &str) -> Id {
    if let Some(&t) = MADE
        .with(|m| m.lock().unwrap().get(identifier).copied())
        .as_ref()
    {
        return t;
    }
    let cls = objc::class_named("UTType").unwrap_or(0);
    let t = objc::make_immortal(objc::create_instance(cls));
    props::set_raw(t, "_identifier", foundation::static_string(identifier));
    MADE.with(|m| m.lock().unwrap().insert(identifier.to_string(), t));
    t
}

fn identifier(t: Id) -> String {
    foundation::string_value(props::get(t, "_identifier")).unwrap_or_default()
}

/// Whether `ident` is `target` or conforms to it through the table.
fn conforms(ident: &str, target: &str) -> bool {
    if target == "public.item" {
        return true;
    }
    let mut cur = ident.to_string();
    for _ in 0..16 {
        if cur == target {
            return true;
        }
        match entry(&cur) {
            Some(e) if !e.2.is_empty() => cur = e.2.to_string(),
            _ => break,
        }
    }
    false
}

fn string_arg(m: &dyn Machine, i: usize) -> String {
    foundation::string_value(m.x(i)).unwrap_or_default()
}

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

/// The data symbols: a variable for each common type, pointing at it.
pub(crate) fn data() -> Vec<(&'static str, u64)> {
    TYPES
        .iter()
        .map(|t| {
            let cell = crate::mem::leak(8);
            // SAFETY: a fresh 8-byte cell.
            unsafe { crate::mem::write(cell, type_for(t.1)) };
            (t.0, cell)
        })
        .collect()
}

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im};
    let Some(cls) = objc::class_named("UTType") else {
        return;
    };
    cm(cls, "typeWithIdentifier:", |m| {
        let id = string_arg(m, 2);
        ret(m, if id.is_empty() { 0 } else { type_for(&id) })
    });
    for sel in [
        "exportedTypeWithIdentifier:",
        "importedTypeWithIdentifier:",
        "exportedTypeWithIdentifier:conformingToType:",
        "importedTypeWithIdentifier:conformingToType:",
    ] {
        cm(cls, sel, |m| {
            let id = string_arg(m, 2);
            ret(m, type_for(&id))
        });
    }
    for sel in [
        "typeWithFilenameExtension:",
        "typeWithFilenameExtension:conformingToType:",
    ] {
        cm(cls, sel, |m| {
            let ext = string_arg(m, 2).to_ascii_lowercase();
            let id = TYPES
                .iter()
                .find(|t| !t.3.is_empty() && t.3 == ext)
                .map_or_else(|| format!("dyn.ext.{ext}"), |t| t.1.to_string());
            ret(m, type_for(&id))
        });
    }
    for sel in ["typeWithMIMEType:", "typeWithMIMEType:conformingToType:"] {
        cm(cls, sel, |m| {
            let mime = string_arg(m, 2).to_ascii_lowercase();
            let t = TYPES
                .iter()
                .find(|t| !t.4.is_empty() && t.4 == mime)
                .map_or(0, |t| type_for(t.1));
            ret(m, t)
        });
    }
    im(cls, "identifier", |m| {
        let v = props::get(m.x(0), "_identifier");
        ret(m, v)
    });
    im(cls, "preferredFilenameExtension", |m| {
        let id = identifier(m.x(0));
        let v = entry(&id)
            .filter(|e| !e.3.is_empty())
            .map_or(0, |e| foundation::static_string(e.3));
        ret(m, v)
    });
    im(cls, "preferredMIMEType", |m| {
        let id = identifier(m.x(0));
        let v = entry(&id)
            .filter(|e| !e.4.is_empty())
            .map_or(0, |e| foundation::static_string(e.4));
        ret(m, v)
    });
    im(cls, "isDynamic", |m| {
        let id = identifier(m.x(0));
        ret(m, id.starts_with("dyn.") as u64)
    });
    im(cls, "isDeclared", |m| {
        let id = identifier(m.x(0));
        ret(m, entry(&id).is_some() as u64)
    });
    im(cls, "isPublicType", |m| {
        let id = identifier(m.x(0));
        ret(m, id.starts_with("public.") as u64)
    });
    im(cls, "conformsToType:", |m| {
        let (a, b) = (identifier(m.x(0)), identifier(m.x(2)));
        ret(m, conforms(&a, &b) as u64)
    });
    im(cls, "isSubtypeOfType:", |m| {
        let (a, b) = (identifier(m.x(0)), identifier(m.x(2)));
        ret(m, (a != b && conforms(&a, &b)) as u64)
    });
    im(cls, "isSupertypeOfType:", |m| {
        let (a, b) = (identifier(m.x(0)), identifier(m.x(2)));
        ret(m, (a != b && conforms(&b, &a)) as u64)
    });
    // Types are unique per identifier, so equality is identity.
    im(cls, "copyWithZone:", |m| {
        let v = m.x(0);
        ret(m, v)
    });
    im(cls, "description", |m| {
        let v = props::get(m.x(0), "_identifier");
        ret(m, v)
    });
}
