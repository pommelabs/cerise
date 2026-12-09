//! Core Media: times, format descriptions, block buffers and sample
//! buffers, and the AVFoundation sample buffer renderers apps hand them
//! to (`AVSampleBufferAudioRenderer`, `AVSampleBufferRenderSynchronizer`).
//!
//! There is no audio output here. The renderers accept every sample
//! buffer they are given and are always ready for more, and the
//! synchronizer keeps the clock an app sets, moving at its rate with the
//! host's uptime, so a player keeps time as if it played (VLC's audio
//! player). Format descriptions, block buffers and sample buffers keep
//! what they were made with, as Apple's Core Media reference describes.
//!
//! A `CMTime` is 24 bytes: value (i64), timescale (i32), flags (u32) and
//! epoch (i64). Being larger than 16 bytes, it is passed by reference and
//! returned through the indirect result register, x8.

use cerise_abi::{HostFn, Machine, Result};

use crate::foundation::{self, collections, props};
use crate::mem;
use crate::objc::{self, Class, Id};

/// `kCMTimeFlags_Valid`.
const VALID: u32 = 1;
/// `kCMFormatDescriptionError_InvalidParameter`.
const INVALID_PARAMETER: u64 = (-12710i64) as u64;
/// `kCMSampleBufferError_RequiredParameterMissing`.
const PARAMETER_MISSING: u64 = (-12731i64) as u64;
/// `kCMMediaType_Audio` ('soun') and `kCMMediaType_Video` ('vide').
const MEDIA_AUDIO: u64 = u32::from_be_bytes(*b"soun") as u64;
const MEDIA_VIDEO: u64 = u32::from_be_bytes(*b"vide") as u64;
/// An `AudioStreamBasicDescription`'s size.
const ASBD_SIZE: usize = 40;
/// A `CMSampleTimingInfo`: duration, presentation and decode time stamps.
const TIMING_SIZE: usize = 72;

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

/// A `CMTime`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Time {
    value: i64,
    timescale: i32,
    flags: u32,
    epoch: i64,
}

impl Time {
    fn new(value: i64, timescale: i32) -> Time {
        Time {
            value,
            timescale,
            flags: VALID,
            epoch: 0,
        }
    }

    fn seconds(self) -> f64 {
        if self.flags & VALID == 0 || self.timescale == 0 {
            return f64::NAN;
        }
        self.value as f64 / self.timescale as f64
    }

    fn from_seconds(seconds: f64, timescale: i32) -> Time {
        if !seconds.is_finite() || timescale <= 0 {
            return Time::default();
        }
        Time::new((seconds * timescale as f64).round() as i64, timescale)
    }

    fn read(p: u64) -> Time {
        if p == 0 {
            return Time::default();
        }
        // SAFETY: the app's CMTime.
        unsafe {
            Time {
                value: mem::read(p),
                timescale: mem::read(p + 8),
                flags: mem::read(p + 12),
                epoch: mem::read(p + 16),
            }
        }
    }

    fn write(self, p: u64) {
        if p == 0 {
            return;
        }
        // SAFETY: room for a CMTime, from the app or the runtime.
        unsafe {
            mem::write(p, self.value);
            mem::write(p + 8, self.timescale);
            mem::write(p + 12, self.flags);
            mem::write(p + 16, self.epoch);
        }
    }
}

/// Returns `t` through the indirect result register.
fn ret_time(m: &mut dyn Machine, t: Time) -> Result<()> {
    t.write(m.x(8));
    Ok(())
}

// ---- Objects -------------------------------------------------------------------

fn class(name: &str) -> Class {
    objc::class_named(name).unwrap_or_else(|| {
        let cls = objc::define_class(name, Some(foundation::nsobject()), true);
        objc::add_method(cls, "dealloc", dealloc);
        cls
    })
}

/// Frees the memory an object owns ("_owned…" pointers).
fn dealloc(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    for key in ["_ownedASBD", "_ownedData", "_ownedTiming"] {
        let p = props::get(obj, key);
        if p != 0 {
            mem::free(p);
        }
    }
    objc::send_super(m, obj, foundation::nsobject(), "dealloc", &[], &[])?;
    Ok(())
}

fn new_object(name: &str) -> Id {
    objc::create_instance(class(name))
}

fn is(obj: Id, name: &str) -> bool {
    obj != 0 && objc::is_kind_of(obj, name)
}

/// Stores a new object at `out`, with status 0, or a parameter error
/// when there is nowhere to store it.
fn give(m: &mut dyn Machine, out: u64, obj: Id) -> Result<()> {
    if out == 0 {
        objc::release(m, obj)?;
        return ret(m, PARAMETER_MISSING);
    }
    // SAFETY: the app's out pointer.
    unsafe { mem::write(out, obj) };
    ret(m, 0)
}

/// Copies `len` bytes from the app's `src` into memory the object owns.
fn own_copy(obj: Id, key: &str, src: u64, len: usize) -> u64 {
    if src == 0 || len == 0 {
        return 0;
    }
    let p = mem::alloc(len);
    // SAFETY: `len` bytes from the app, into a fresh allocation.
    unsafe { std::ptr::copy_nonoverlapping(src as *const u8, p as *mut u8, len) };
    props::set_raw(obj, key, p);
    p
}

/// The `n`th stack argument (0-based) of a call with more than eight
/// integer arguments.
fn stack_arg(m: &dyn Machine, n: u64) -> u64 {
    // SAFETY: the caller's stack arguments, 8 bytes each.
    unsafe { mem::read(m.sp() + 8 * n) }
}

// ---- Format descriptions ---------------------------------------------------------

fn format_description(m: &mut dyn Machine, media: u64, sub: u64, extensions: Id) -> Result<Id> {
    let d = new_object("_CMFormatDescription");
    props::set_raw(d, "mediaType", media);
    props::set_raw(d, "mediaSubType", sub);
    props::set_object(m, d, "extensions", extensions)?;
    Ok(d)
}

/// `CMAudioFormatDescriptionCreate(allocator, asbd, layoutSize, layout,
/// cookieSize, cookie, extensions, out)`.
fn audio_format_create(m: &mut dyn Machine) -> Result<()> {
    let (asbd, extensions, out) = (m.x(1), m.x(6), m.x(7));
    if asbd == 0 {
        return ret(m, INVALID_PARAMETER);
    }
    // SAFETY: the app's AudioStreamBasicDescription; mFormatID at 8.
    let format_id: u32 = unsafe { mem::read(asbd + 8) };
    let d = format_description(m, MEDIA_AUDIO, format_id as u64, extensions)?;
    own_copy(d, "_ownedASBD", asbd, ASBD_SIZE);
    give(m, out, d)
}

/// `CMVideoFormatDescriptionCreate(allocator, codec, width, height,
/// extensions, out)`.
fn video_format_create(m: &mut dyn Machine) -> Result<()> {
    let (codec, width, height, extensions, out) = (
        m.x(1) & 0xffff_ffff,
        m.x(2) & 0xffff_ffff,
        m.x(3) & 0xffff_ffff,
        m.x(4),
        m.x(5),
    );
    let d = format_description(m, MEDIA_VIDEO, codec, extensions)?;
    props::set_raw(d, "width", width);
    props::set_raw(d, "height", height);
    give(m, out, d)
}

/// `CMVideoFormatDescriptionCreateForImageBuffer(allocator, buffer, out)`:
/// the image buffer's size, as a raw-pixel video description.
fn video_format_for_image(m: &mut dyn Machine) -> Result<()> {
    let (image, out) = (m.x(1), m.x(2));
    if image == 0 {
        return ret(m, INVALID_PARAMETER);
    }
    let (w, h) = image_size(m, image)?;
    let d = format_description(m, MEDIA_VIDEO, 0, 0)?;
    props::set_raw(d, "width", w);
    props::set_raw(d, "height", h);
    give(m, out, d)
}

/// An image buffer's size in pixels, from its own accessors when it has
/// them.
fn image_size(m: &mut dyn Machine, image: Id) -> Result<(u64, u64)> {
    let mut size = [0u64; 2];
    for (i, sel) in ["width", "height"].into_iter().enumerate() {
        if objc::responds_to(image, objc::sel(sel)) {
            size[i] = objc::send(m, image, sel, &[])?;
        } else {
            size[i] = props::get(image, sel);
        }
    }
    Ok((size[0], size[1]))
}

/// `CMFormatDescriptionGetExtension(description, key)`.
fn format_get_extension(m: &mut dyn Machine) -> Result<()> {
    let (d, key) = (m.x(0), m.x(1));
    let ext = props::get(d, "extensions");
    if !is(d, "_CMFormatDescription") || ext == 0 || key == 0 {
        return ret(m, 0);
    }
    let v = collections::lookup(m, ext, key)?.unwrap_or(0);
    ret(m, v)
}

// ---- Block buffers -------------------------------------------------------------

/// `CMBlockBufferCreateWithMemoryBlock(allocator, block, blockLength,
/// blockAllocator, customSource, offset, dataLength, flags, out)`: the
/// app's block, or a new one of `blockLength` bytes the buffer owns. The
/// out pointer is the first stack argument.
fn block_create(m: &mut dyn Machine) -> Result<()> {
    let (block, block_len, offset, data_len) = (m.x(1), m.x(2), m.x(5), m.x(6));
    let out = stack_arg(m, 0);
    let b = new_object("_CMBlockBuffer");
    let data = if block == 0 {
        let p = mem::alloc(block_len.max(1) as usize);
        props::set_raw(b, "_ownedData", p);
        p
    } else {
        block
    };
    props::set_raw(b, "_data", data + offset);
    props::set_raw(b, "_length", data_len);
    give(m, out, b)
}

/// `CMBlockBufferGetDataLength(buffer)`.
fn block_length(m: &mut dyn Machine) -> Result<()> {
    let b = m.x(0);
    let len = if is(b, "_CMBlockBuffer") {
        props::get(b, "_length")
    } else {
        0
    };
    ret(m, len)
}

/// `CMBlockBufferGetDataPointer(buffer, offset, lengthAtOffset,
/// totalLength, dataPointer)`.
fn block_pointer(m: &mut dyn Machine) -> Result<()> {
    let (b, offset, at_offset, total, pointer) = (m.x(0), m.x(1), m.x(2), m.x(3), m.x(4));
    if !is(b, "_CMBlockBuffer") {
        return ret(m, PARAMETER_MISSING);
    }
    let (data, len) = (props::get(b, "_data"), props::get(b, "_length"));
    if offset > len {
        return ret(m, INVALID_PARAMETER);
    }
    // SAFETY: the app's out pointers.
    unsafe {
        if at_offset != 0 {
            mem::write(at_offset, len - offset);
        }
        if total != 0 {
            mem::write(total, len);
        }
        if pointer != 0 {
            mem::write(pointer, data + offset);
        }
    }
    ret(m, 0)
}

/// `CMBlockBufferCopyDataBytes(buffer, offset, length, destination)`.
fn block_copy(m: &mut dyn Machine) -> Result<()> {
    let (b, offset, len, dest) = (m.x(0), m.x(1), m.x(2), m.x(3));
    if !is(b, "_CMBlockBuffer") || dest == 0 {
        return ret(m, PARAMETER_MISSING);
    }
    let (data, total) = (props::get(b, "_data"), props::get(b, "_length"));
    if offset + len > total {
        return ret(m, INVALID_PARAMETER);
    }
    // SAFETY: `len` bytes inside the block, to the app's destination.
    unsafe {
        std::ptr::copy_nonoverlapping((data + offset) as *const u8, dest as *mut u8, len as usize)
    };
    ret(m, 0)
}

// ---- Sample buffers ------------------------------------------------------------

/// A sample buffer with its data, description, sample count, first timing
/// entry and total size.
// The arguments mirror CMSampleBufferCreate's own.
#[allow(clippy::too_many_arguments)]
fn sample_buffer(
    m: &mut dyn Machine,
    data: Id,
    description: Id,
    samples: u64,
    timing: u64,
    timing_entries: u64,
    sizes: u64,
    size_entries: u64,
) -> Result<Id> {
    let s = new_object("_CMSampleBuffer");
    props::set_object(m, s, "dataBuffer", data)?;
    props::set_object(m, s, "formatDescription", description)?;
    props::set_raw(s, "numSamples", samples);
    if timing_entries > 0 {
        own_copy(s, "_ownedTiming", timing, TIMING_SIZE);
    }
    let total = if size_entries == 0 || sizes == 0 {
        if data != 0 {
            props::get(data, "_length")
        } else {
            0
        }
    } else if size_entries == 1 {
        // SAFETY: the app's size array of one entry: every sample's size.
        unsafe { mem::read::<u64>(sizes) * samples }
    } else {
        // SAFETY: the app's size array of `size_entries` entries.
        (0..size_entries)
            .map(|i| unsafe { mem::read::<u64>(sizes + 8 * i) })
            .sum()
    };
    props::set_raw(s, "totalSize", total);
    Ok(s)
}

/// `CMSampleBufferCreate(allocator, data, dataReady, callback, refcon,
/// description, samples, timingEntries, timing, sizeEntries, sizes,
/// out)`: the last four arguments are on the stack.
fn sample_create(m: &mut dyn Machine) -> Result<()> {
    let (data, description, samples, timing_entries) = (m.x(1), m.x(5), m.x(6), m.x(7));
    let (timing, size_entries, sizes, out) = (
        stack_arg(m, 0),
        stack_arg(m, 1),
        stack_arg(m, 2),
        stack_arg(m, 3),
    );
    let s = sample_buffer(
        m,
        data,
        description,
        samples,
        timing,
        timing_entries,
        sizes,
        size_entries,
    )?;
    give(m, out, s)
}

/// `CMSampleBufferCreateReady(allocator, data, description, samples,
/// timingEntries, timing, sizeEntries, sizes, out)`: out is on the stack.
fn sample_create_ready(m: &mut dyn Machine) -> Result<()> {
    let (data, description, samples, timing_entries, timing, size_entries, sizes) =
        (m.x(1), m.x(2), m.x(3), m.x(4), m.x(5), m.x(6), m.x(7));
    let out = stack_arg(m, 0);
    let s = sample_buffer(
        m,
        data,
        description,
        samples,
        timing,
        timing_entries,
        sizes,
        size_entries,
    )?;
    give(m, out, s)
}

/// `CMSampleBufferCreateReadyWithImageBuffer(allocator, image,
/// description, timing, out)`: one sample, the image.
fn sample_create_with_image(m: &mut dyn Machine) -> Result<()> {
    let (image, description, timing, out) = (m.x(1), m.x(2), m.x(3), m.x(4));
    let s = sample_buffer(m, 0, description, 1, timing, 1, 0, 0)?;
    props::set_object(m, s, "imageBuffer", image)?;
    give(m, out, s)
}

fn sample_prop(m: &mut dyn Machine, key: &str) -> Result<()> {
    let s = m.x(0);
    let v = if is(s, "_CMSampleBuffer") {
        props::get(s, key)
    } else {
        0
    };
    ret(m, v)
}

/// The sample buffer's first timing entry's time at `offset` (0 duration,
/// 24 presentation, 48 decode).
fn sample_time(m: &mut dyn Machine, offset: u64) -> Result<()> {
    let s = m.x(0);
    let timing = if is(s, "_CMSampleBuffer") {
        props::get(s, "_ownedTiming")
    } else {
        0
    };
    let t = if timing == 0 {
        Time::default()
    } else {
        Time::read(timing + offset)
    };
    ret_time(m, t)
}

/// `CMSampleBufferGetSampleAttachmentsArray(buffer, create)`: a mutable
/// dictionary per sample, made on first asking when `create` is set.
fn sample_attachments(m: &mut dyn Machine) -> Result<()> {
    let (s, create) = (m.x(0), m.x(1) & 0xff != 0);
    if !is(s, "_CMSampleBuffer") {
        return ret(m, 0);
    }
    let existing = props::get(s, "_attachments");
    if existing != 0 || !create {
        return ret(m, existing);
    }
    let cls = objc::class_named("NSMutableDictionary").unwrap_or(0);
    let mut dicts = Vec::new();
    for _ in 0..props::get(s, "numSamples").max(1) {
        let d = objc::send(m, cls, "new", &[])?;
        dicts.push(d);
    }
    let array = collections::array(&dicts);
    for d in dicts {
        objc::release(m, d)?;
    }
    props::set_object(m, s, "_attachments", array)?;
    ret(m, array)
}

/// `CMSampleBufferCallForEachSample(buffer, callback, refcon)`: calls
/// `callback(buffer, index, refcon)` for each sample, until it returns an
/// error.
fn sample_for_each(m: &mut dyn Machine) -> Result<()> {
    let (s, callback, refcon) = (m.x(0), m.x(1), m.x(2));
    if !is(s, "_CMSampleBuffer") || callback == 0 {
        return ret(m, PARAMETER_MISSING);
    }
    for i in 0..props::get(s, "numSamples") {
        m.call(callback, &[s, i, refcon], &[])?;
        let status = m.x(0) & 0xffff_ffff;
        if status != 0 {
            return ret(m, status);
        }
    }
    ret(m, 0)
}

// ---- Times ---------------------------------------------------------------------

/// `CMTimeConvertScale(time, timescale, rounding)`, rounding to nearest.
fn time_convert_scale(m: &mut dyn Machine) -> Result<()> {
    let (t, scale) = (Time::read(m.x(0)), m.x(1) as i32);
    let out = if t.flags & VALID == 0 || scale <= 0 {
        t
    } else {
        Time {
            value: (t.value as f64 * scale as f64 / t.timescale.max(1) as f64).round() as i64,
            timescale: scale,
            ..t
        }
    };
    ret_time(m, out)
}

/// `CMTimeRangeMake(start, duration)`: the two times, returned through x8.
fn time_range_make(m: &mut dyn Machine) -> Result<()> {
    let (start, duration, out) = (Time::read(m.x(0)), Time::read(m.x(1)), m.x(8));
    start.write(out);
    duration.write(out + 24);
    Ok(())
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CMTimeMake", |m| {
            let (value, scale) = (m.x(0) as i64, m.x(1) as i32);
            ret_time(m, Time::new(value, scale))
        }),
        ("_CMTimeMakeWithSeconds", |m| {
            let (seconds, scale) = (m.d(0), m.x(0) as i32);
            ret_time(m, Time::from_seconds(seconds, scale))
        }),
        ("_CMTimeGetSeconds", |m| {
            let s = Time::read(m.x(0)).seconds();
            m.set_d(0, s);
            Ok(())
        }),
        ("_CMTimeConvertScale", time_convert_scale),
        ("_CMTimeRangeMake", time_range_make),
        ("_CMAudioFormatDescriptionCreate", audio_format_create),
        ("_CMAudioFormatDescriptionGetStreamBasicDescription", |m| {
            let d = m.x(0);
            let p = if is(d, "_CMFormatDescription") {
                props::get(d, "_ownedASBD")
            } else {
                0
            };
            ret(m, p)
        }),
        ("_CMVideoFormatDescriptionCreate", video_format_create),
        (
            "_CMVideoFormatDescriptionCreateForImageBuffer",
            video_format_for_image,
        ),
        // No parameter sets: descriptions here aren't parsed from H.264.
        ("_CMVideoFormatDescriptionGetH264ParameterSetAtIndex", |m| {
            ret(m, INVALID_PARAMETER)
        }),
        ("_CMFormatDescriptionGetExtension", format_get_extension),
        ("_CMFormatDescriptionGetMediaType", |m| {
            let d = m.x(0);
            ret(m, props::get(d, "mediaType"))
        }),
        ("_CMFormatDescriptionGetMediaSubType", |m| {
            let d = m.x(0);
            ret(m, props::get(d, "mediaSubType"))
        }),
        ("_CMBlockBufferCreateWithMemoryBlock", block_create),
        ("_CMBlockBufferGetDataLength", block_length),
        ("_CMBlockBufferGetDataPointer", block_pointer),
        ("_CMBlockBufferCopyDataBytes", block_copy),
        ("_CMSampleBufferCreate", sample_create),
        ("_CMSampleBufferCreateReady", sample_create_ready),
        (
            "_CMSampleBufferCreateReadyWithImageBuffer",
            sample_create_with_image,
        ),
        ("_CMSampleBufferGetDataBuffer", |m| {
            sample_prop(m, "dataBuffer")
        }),
        ("_CMSampleBufferGetImageBuffer", |m| {
            sample_prop(m, "imageBuffer")
        }),
        ("_CMSampleBufferGetFormatDescription", |m| {
            sample_prop(m, "formatDescription")
        }),
        ("_CMSampleBufferGetNumSamples", |m| {
            sample_prop(m, "numSamples")
        }),
        ("_CMSampleBufferGetTotalSampleSize", |m| {
            sample_prop(m, "totalSize")
        }),
        ("_CMSampleBufferGetDuration", |m| sample_time(m, 0)),
        ("_CMSampleBufferGetPresentationTimeStamp", |m| {
            sample_time(m, 24)
        }),
        ("_CMSampleBufferGetDecodeTimeStamp", |m| sample_time(m, 48)),
        (
            "_CMSampleBufferGetSampleAttachmentsArray",
            sample_attachments,
        ),
        ("_CMSampleBufferCallForEachSample", sample_for_each),
        ("_CMSampleBufferIsValid", |m| {
            let ok = is(m.x(0), "_CMSampleBuffer");
            ret(m, ok as u64)
        }),
        ("_CMSampleBufferDataIsReady", |m| {
            let ok = is(m.x(0), "_CMSampleBuffer");
            ret(m, ok as u64)
        }),
    ]
}

// ---- Renderers -------------------------------------------------------------------

/// The synchronizer's clock: the time it was set to, when, and its rate.
fn clock_now(obj: Id) -> f64 {
    let anchor = props::get_f64(obj, "_anchorSeconds");
    let host = props::get_f64(obj, "_anchorHost");
    let rate = props::get_f64(obj, "_rate");
    anchor + (crate::libsystem::uptime_seconds() - host) * rate
}

/// Sets the synchronizer's clock to `seconds` (now, if `None`) at `rate`.
fn set_clock(obj: Id, rate: f64, seconds: Option<f64>) {
    let at = seconds.unwrap_or_else(|| clock_now(obj));
    props::set_raw(obj, "_anchorSeconds", at.to_bits());
    props::set_raw(
        obj,
        "_anchorHost",
        crate::libsystem::uptime_seconds().to_bits(),
    );
    props::set_raw(obj, "_rate", rate.to_bits());
}

fn ret_float(m: &mut dyn Machine, v: f64) -> Result<()> {
    m.set_d(0, v);
    Ok(())
}

/// A token for a time observer, which never fires.
fn observer_token(m: &mut dyn Machine) -> Result<()> {
    let o = objc::send(m, foundation::nsobject(), "new", &[])?;
    ret(m, objc::autorelease(o))
}

/// Runs a completion handler taking a BOOL with YES on the main queue.
fn complete_later(handler: Id) -> Result<()> {
    if handler == 0 {
        return Ok(());
    }
    let handler = objc::retain(handler);
    crate::dispatch::async_host(
        crate::dispatch::main_queue(),
        Box::new(move |m: &mut dyn Machine| {
            crate::blocks::invoke(m, handler, &[1])?;
            objc::release(m, handler)
        }),
    )
}

pub(crate) fn setup() {
    use objc::add_method as im;
    let (Some(renderer), Some(sync)) = (
        objc::class_named("AVSampleBufferAudioRenderer"),
        objc::class_named("AVSampleBufferRenderSynchronizer"),
    ) else {
        return;
    };
    props::objects(
        renderer,
        &["audioTimePitchAlgorithm", "audioOutputDeviceUniqueID"],
    );
    props::scalars(renderer, &[("isMuted", 0)]);
    for (sel, f) in [
        (
            "init",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                props::set_raw(obj, "_volume", 1f64.to_bits());
                ret(m, obj)
            }) as HostFn,
        ),
        ("volume", |m| {
            let v = props::get_f64(m.x(0), "_volume");
            ret_float(m, v)
        }),
        ("setVolume:", |m| {
            props::set_raw(m.x(0), "_volume", m.d(0).to_bits());
            Ok(())
        }),
        // AVQueuedSampleBufferRenderingStatusRendering.
        ("status", |m| ret(m, 1)),
        ("error", |m| ret(m, 0)),
        ("isReadyForMoreMediaData", |m| ret(m, 1)),
        ("hasSufficientMediaDataForReliablePlaybackStart", |m| {
            ret(m, 1)
        }),
        ("enqueueSampleBuffer:", |_| Ok(())),
        ("flush", |_| Ok(())),
        ("flushFromSourceTime:completionHandler:", |m| {
            let handler = m.x(3);
            complete_later(handler)
        }),
        // Always ready: the block is asked once for what the app has.
        ("requestMediaDataWhenReadyOnQueue:usingBlock:", |m| {
            let (queue, block) = (m.x(2), m.x(3));
            if block == 0 {
                return Ok(());
            }
            let block = objc::retain(block);
            let q = if queue != 0 {
                queue
            } else {
                crate::dispatch::main_queue()
            };
            crate::dispatch::async_host(
                q,
                Box::new(move |m: &mut dyn Machine| {
                    crate::blocks::invoke(m, block, &[])?;
                    objc::release(m, block)
                }),
            )
        }),
        ("stopRequestingMediaData", |_| Ok(())),
    ] {
        im(renderer, sel, f);
    }

    props::objects(sync, &["_renderers"]);
    // Kept only: playback here never waits for media data.
    props::scalars(sync, &[("delaysRateChangeUntilHasSufficientMediaData", 1)]);
    for (sel, f) in [
        (
            "init",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                set_clock(obj, 0.0, Some(0.0));
                ret(m, obj)
            }) as HostFn,
        ),
        ("addRenderer:", |m| {
            let (obj, r) = (m.x(0), m.x(2));
            let mut list = collections::items(props::get(obj, "_renderers"));
            if r != 0 && !list.contains(&r) {
                list.push(r);
            }
            let a = collections::array(&list);
            props::set_object(m, obj, "_renderers", a)
        }),
        ("removeRenderer:atTime:completionHandler:", |m| {
            let (obj, r, handler) = (m.x(0), m.x(2), m.x(4));
            let list: Vec<Id> = collections::items(props::get(obj, "_renderers"))
                .into_iter()
                .filter(|&x| x != r)
                .collect();
            let a = collections::array(&list);
            props::set_object(m, obj, "_renderers", a)?;
            complete_later(handler)
        }),
        ("renderers", |m| {
            let list = props::get(m.x(0), "_renderers");
            let a = if list != 0 {
                list
            } else {
                collections::array(&[])
            };
            ret(m, a)
        }),
        ("rate", |m| {
            let r = props::get_f64(m.x(0), "_rate");
            ret_float(m, r)
        }),
        ("setRate:", |m| {
            let (obj, rate) = (m.x(0), m.d(0));
            set_clock(obj, rate, None);
            Ok(())
        }),
        ("setRate:time:", |m| {
            let (obj, rate, t) = (m.x(0), m.d(0), Time::read(m.x(2)));
            set_clock(obj, rate, Some(t.seconds()).filter(|s| s.is_finite()));
            Ok(())
        }),
        ("setRate:time:atHostTime:", |m| {
            let (obj, rate, t) = (m.x(0), m.d(0), Time::read(m.x(2)));
            set_clock(obj, rate, Some(t.seconds()).filter(|s| s.is_finite()));
            Ok(())
        }),
        ("currentTime", |m| {
            let s = clock_now(m.x(0));
            ret_time(m, Time::from_seconds(s, 1_000_000_000))
        }),
        ("timebase", |m| ret(m, 0)),
        (
            "addPeriodicTimeObserverForInterval:queue:usingBlock:",
            observer_token,
        ),
        (
            "addBoundaryTimeObserverForTimes:queue:usingBlock:",
            observer_token,
        ),
        ("removeTimeObserver:", |_| Ok(())),
    ] {
        im(sync, sel, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_convert_between_seconds_and_scales() {
        let t = Time::from_seconds(1.5, 600);
        assert_eq!((t.value, t.timescale, t.flags), (900, 600, VALID));
        assert_eq!(t.seconds(), 1.5);
        assert!(Time::default().seconds().is_nan());
    }

    #[test]
    fn times_round_trip_through_memory() {
        let p = mem::alloc(24);
        let t = Time::new(-7, 44100);
        t.write(p);
        assert_eq!(Time::read(p), t);
        mem::free(p);
    }
}
