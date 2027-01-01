//! C adapter for the native macOS app. The public contract is in include/zbs_core.h.
//! The only persistent object is one exclusively owned router per input stream.
use std::{
    ffi::{CStr, CString, c_char, c_void},
    panic::{AssertUnwindSafe, catch_unwind},
    ptr, slice,
    time::Duration,
};
use zbs_core::{ConfigError, Configuration, Control, Decision, Modifier, Mouse, Phase, Router};

#[repr(u8)]
pub enum Validation {
    Valid,
    Format,
    Version,
    Mouse,
    Control,
    Binding,
    Shortcut,
}

/// # Safety
/// A non-null data pointer must address `len` readable bytes for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zbs_validate(data: *const u8, len: usize) -> Validation {
    if data.is_null() {
        return Validation::Format;
    }
    catch_unwind(|| {
        // SAFETY: data is borrowed from the caller as specified above.
        match Configuration::parse(unsafe { slice::from_raw_parts(data, len) }) {
            Ok(_) => Validation::Valid,
            Err(ConfigError::Format(_)) => Validation::Format,
            Err(ConfigError::Version(_)) => Validation::Version,
            Err(ConfigError::Mouse(_)) => Validation::Mouse,
            Err(ConfigError::Control(_)) => Validation::Control,
            Err(ConfigError::Binding(_)) => Validation::Binding,
            Err(ConfigError::Shortcut(_)) => Validation::Shortcut,
        }
    })
    .unwrap_or(Validation::Format)
}

/// # Safety
/// The caller supplies a buffer of `len` bytes and a NUL-terminated app ID.
/// The returned string belongs to the caller until zbs_profile_free.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zbs_profile(
    data: *const u8,
    len: usize,
    app: *const c_char,
) -> *mut c_char {
    if data.is_null() || app.is_null() {
        return ptr::null_mut();
    }
    catch_unwind(|| {
        // SAFETY: both inputs remain live for this call.
        let bytes = unsafe { slice::from_raw_parts(data, len) };
        let app = unsafe { CStr::from_ptr(app) }.to_str().ok()?;
        let mouse: Mouse = serde_json::from_slice(bytes).ok()?;
        let profile = mouse.resolved_profile(app);
        CString::new(serde_json::to_vec(&profile).ok()?).ok()
    })
    .ok()
    .flatten()
    .map_or(ptr::null_mut(), CString::into_raw)
}

/// # Safety
/// Pass the original, unmodified result of zbs_profile at most once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zbs_profile_free(json: *mut c_char) {
    if !json.is_null() {
        // SAFETY: ownership passes back to the same allocator.
        drop(unsafe { CString::from_raw(json) });
    }
}

/// # Safety
/// `source` is null for a new stream or a live, unmodified stream to clone.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zbs_stream_new(source: *const Router<u32>) -> *mut Router<u32> {
    // SAFETY: the source, when present, is borrowed only for this clone.
    let router = unsafe { source.as_ref() }.cloned().unwrap_or_default();
    Box::into_raw(Box::new(router))
}

/// # Safety
/// The caller returns a stream from zbs_stream_new once, outside any callback.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zbs_stream_free(stream: *mut Router<u32>) {
    if !stream.is_null() {
        // SAFETY: the caller has relinquished its exclusive handle.
        drop(unsafe { Box::from_raw(stream) });
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn zbs_repeat_interval_ns() -> u64 {
    Router::<u32>::REPEAT_INTERVAL.as_nanos() as u64
}

#[repr(C)]
pub struct Event {
    control: u8,
    phase: u8,
    layer: u8,
    action: u8,
    shortcut: u32,
    time_ns: u64,
}

#[repr(u8)]
pub enum Outcome {
    Pass,
    Consume,
    Send,
}

/// # Safety
/// The stream must be exclusively borrowed until this call returns.
/// A supplied delivery callback must accept `context` and must not reenter
/// the same stream. Neither argument is stored.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn zbs_route(
    stream: *mut Router<u32>,
    event: Event,
    context: *mut c_void,
    deliver: Option<extern "C" fn(*mut c_void) -> bool>,
) -> Outcome {
    // SAFETY: the owning Swift wrapper ensures exclusive access.
    let Some(router) = (unsafe { stream.as_mut() }) else {
        return Outcome::Pass;
    };
    let control = match event.control {
        1 => Control::TiltLeft,
        2 => Control::TiltRight,
        n => match Control::button(n) {
            Some(c) => c,
            None => return Outcome::Pass,
        },
    };
    let phase = match event.phase {
        0 => Phase::Down,
        1 => Phase::Up,
        2 => Phase::Drag,
        3 => Phase::Scroll,
        _ => return Outcome::Pass,
    };
    let layer = match event.layer {
        0 => None,
        1 => Some(Modifier::Control),
        2 => Some(Modifier::Shift),
        3 => Some(Modifier::Option),
        4 => Some(Modifier::Command),
        _ => return Outcome::Pass,
    };
    let decision = match event.action {
        1 => Decision::Consume,
        2 => Decision::Send(event.shortcut),
        _ => Decision::Pass,
    };
    let now = Duration::from_nanos(event.time_ns);
    catch_unwind(AssertUnwindSafe(|| {
        match router.route_resolved(control, phase, layer, decision, now, |_| {
            deliver.is_some_and(|send| send(context))
        }) {
            Decision::Pass => Outcome::Pass,
            Decision::Consume => Outcome::Consume,
            Decision::Send(_) => Outcome::Send,
        }
    }))
    .unwrap_or(Outcome::Pass)
}
