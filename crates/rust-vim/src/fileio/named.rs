use super::EncodeError;
use rv_core::ByteText;
use rv_engine::BadCharBehavior;
use std::ffi::CString;

struct NameLocale {
    locale: libc::locale_t,
    previous: libc::locale_t,
}
impl NameLocale {
    fn enter() -> Option<Self> {
        // SAFETY: The empty name selects the environment locale. The new handle
        // is owned here and only selected on this calling thread.
        let locale =
            unsafe { libc::newlocale(libc::LC_CTYPE_MASK, c"".as_ptr(), std::ptr::null_mut()) };
        if locale.is_null() {
            return None;
        }
        // SAFETY: locale is a live handle; uselocale affects only this thread.
        let previous = unsafe { libc::uselocale(locale) };
        if previous.is_null() {
            // SAFETY: Selection failed, so the owned handle is not active.
            unsafe { libc::freelocale(locale) };
            return None;
        }
        Some(Self { locale, previous })
    }
}
impl Drop for NameLocale {
    fn drop(&mut self) {
        // SAFETY: The guard stays on its original thread. Restore its prior
        // selection before releasing the private locale handle.
        unsafe {
            libc::uselocale(self.previous);
            libc::freelocale(self.locale);
        }
    }
}

struct Converter {
    descriptor: libc::iconv_t,
    _locale: Option<NameLocale>,
}
impl Converter {
    fn open(to: impl AsRef<[u8]>, from: impl AsRef<[u8]>) -> Option<Self> {
        let to = CString::new(to.as_ref()).ok()?;
        let from = CString::new(from.as_ref()).ok()?;
        let locale = NameLocale::enter();
        // SAFETY: Both names are live NUL-terminated strings. The returned
        // descriptor is private to this call path and closed by Drop.
        let descriptor = unsafe { libc::iconv_open(to.as_ptr(), from.as_ptr()) };
        if descriptor == usize::MAX as libc::iconv_t {
            None
        } else {
            Some(Self {
                descriptor,
                _locale: locale,
            })
        }
    }
    fn convert(&mut self, input: &mut &[u8]) -> (Vec<u8>, Option<i32>) {
        let mut source = input.as_ptr() as *mut libc::c_char;
        let mut remaining = input.len();
        let mut output = vec![0u8; 8192];
        let mut target = output.as_mut_ptr().cast::<libc::c_char>();
        let mut space = output.len();
        // SAFETY: iconv advances the source/target pointers within their slices.
        // It does not mutate source bytes. Both slices and the unique descriptor
        // remain live for the entire call.
        let result = unsafe {
            libc::iconv(
                self.descriptor,
                &mut source,
                &mut remaining,
                &mut target,
                &mut space,
            )
        };
        let error =
            (result == usize::MAX).then(|| std::io::Error::last_os_error().raw_os_error().unwrap());
        *input = &input[input.len() - remaining..];
        output.truncate(output.len() - space);
        (output, error)
    }
}
impl Drop for Converter {
    fn drop(&mut self) {
        // SAFETY: This instance owns a successfully opened, unshared descriptor.
        unsafe { libc::iconv_close(self.descriptor) };
    }
}
fn backend_name(name: &ByteText) -> Vec<u8> {
    let bytes = name.to_bytes();
    bytes
        .strip_prefix(b"8bit-")
        .or_else(|| bytes.strip_prefix(b"2byte-"))
        .unwrap_or(&bytes)
        .to_vec()
}
pub(super) fn can_decode(name: &ByteText) -> bool {
    Converter::open("utf-8", backend_name(name)).is_some()
}
pub(super) fn can_encode(name: &ByteText) -> bool {
    Converter::open(backend_name(name), "utf-8").is_some()
}
pub(super) fn decode(
    mut input: &[u8],
    name: &ByteText,
    bad: BadCharBehavior,
) -> Option<super::forced::Decoded> {
    if let Some(decoded) = super::unicode::decode(input, name.as_str(), bad) {
        return Some(decoded);
    }
    let mut converter = Converter::open("utf-8", backend_name(name))?;
    let mut text = ByteText::from("");
    let mut replaced = false;
    let mut format_prefix_len = None;
    while !input.is_empty() {
        let (output, error) = converter.convert(&mut input);
        text.push_bytes(&output);
        match error {
            None => break,
            Some(libc::E2BIG) => continue,
            Some(libc::EINVAL) => {
                format_prefix_len = Some(text.len());
                if bad == BadCharBehavior::Keep {
                    text.push_bytes(input);
                }
                replaced = true;
                break;
            }
            Some(_) => {
                super::forced::append_bad(&mut text, &input[..1], bad);
                input = &input[1..];
                replaced = true;
            }
        }
    }
    Some(super::forced::Decoded {
        format_prefix_len: format_prefix_len.unwrap_or(text.len()),
        text,
        replaced,
    })
}
pub(super) fn encode(name: &ByteText, input: &[u8]) -> Result<Vec<u8>, EncodeError> {
    if let Some(encoded) = super::unicode::encode(name.as_str(), input) {
        return encoded;
    }
    encode_chunked(name, input).map(|chunks| chunks.bytes)
}
pub(super) fn encode_chunked(
    name: &ByteText,
    input: &[u8],
) -> Result<super::shell_input::Converted, EncodeError> {
    encode_chunked_controlled(name, input, |_| Ok(()))
}
pub(super) fn encode_chunked_controlled(
    name: &ByteText,
    input: &[u8],
    mut check: impl FnMut(usize) -> Result<(), EncodeError>,
) -> Result<super::shell_input::Converted, EncodeError> {
    if let Some(encoded) =
        super::unicode::encode_chunked_controlled(name.as_str(), input, &mut check)
    {
        return encoded;
    }
    let mut converter = Converter::open(backend_name(name), "utf-8").ok_or(EncodeError)?;
    let mut bytes = Vec::new();
    let mut ends = Vec::new();
    let mut rest = Vec::new();
    // Native keeps both shift state and an incomplete suffix between its
    // conversion-checking pass and its actual write pass.
    for checking in [true, false] {
        for (index, chunk) in input.chunks(8192).enumerate() {
            let mut combined = std::mem::take(&mut rest);
            combined.extend_from_slice(chunk);
            let mut remaining = combined.as_slice();
            while !remaining.is_empty() {
                let (output, error) = converter.convert(&mut remaining);
                if !checking {
                    bytes.extend_from_slice(&output);
                }
                match error {
                    None => break,
                    Some(libc::E2BIG) => continue,
                    Some(libc::EINVAL) if remaining.len() <= 30 => {
                        rest.extend_from_slice(remaining);
                        break;
                    }
                    Some(_) => return Err(EncodeError),
                }
            }
            if checking {
                check(index)?;
            } else {
                ends.push(bytes.len());
            }
        }
    }
    Ok(super::shell_input::Converted { bytes, ends })
}
pub(super) fn encode_shell_chunked_controlled(
    name: &ByteText,
    input: &[u8],
    mut check: impl FnMut(usize) -> Result<(), EncodeError>,
) -> Result<super::shell_input::Converted, EncodeError> {
    if let Some(encoded) =
        super::unicode::encode_shell_chunked_controlled(name.as_str(), input, &mut check)
    {
        return encoded;
    }
    encode_chunked_controlled(name, input, check)
}
