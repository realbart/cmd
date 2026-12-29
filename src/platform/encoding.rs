//! Conservative identification of locale encodings without emoji.

#[cfg(target_os = "linux")]
pub fn locale_excludes_emoji() -> bool {
    use std::ffi::CStr;
    use std::ptr;

    // SAFETY: the empty name asks libc for the environment's locale without
    // changing the process-wide locale. The returned locale is freed below.
    unsafe {
        let locale = libc::newlocale(libc::LC_CTYPE_MASK, c"".as_ptr(), ptr::null_mut());
        if locale.is_null() {
            return false;
        }
        let codeset = libc::nl_langinfo_l(libc::CODESET, locale);
        let result = !codeset.is_null() && excludes_emoji(CStr::from_ptr(codeset).to_bytes());
        libc::freelocale(locale);
        result
    }
}

// Without a supported locale query, emoji support is unknown.
#[cfg(not(target_os = "linux"))]
pub fn locale_excludes_emoji() -> bool {
    false
}

#[cfg(target_os = "linux")]
fn excludes_emoji(codeset: &[u8]) -> bool {
    let normalized: Vec<u8> = codeset.iter().copied()
        .filter(|byte| !matches!(byte, b'-' | b'_' | b'.'))
        .map(|byte| byte.to_ascii_uppercase())
        .collect();
    if matches!(normalized.as_slice(), b"ASCII" | b"USASCII" | b"ANSIX341968") {
        return true;
    }
    let suffix = normalized.strip_prefix(b"ISO8859");
    if let Some(number) = suffix.and_then(|number| std::str::from_utf8(number).ok())
        .and_then(|number| number.parse::<u8>().ok())
    {
        return (1..=16).contains(&number) && number != 12;
    }
    let suffix = normalized.strip_prefix(b"CP").or_else(|| normalized.strip_prefix(b"WINDOWS"));
    suffix.and_then(|number| std::str::from_utf8(number).ok())
        .and_then(|number| number.parse::<u16>().ok())
        .is_some_and(|number| (1250..=1258).contains(&number))
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::excludes_emoji;

    #[test]
    fn only_known_non_emoji_encodings_are_classified() {
        for codeset in [b"ANSI_X3.4-1968".as_slice(), b"ISO-8859-1", b"WINDOWS-1252"] {
            assert!(excludes_emoji(codeset));
        }
        for codeset in [b"UTF-8".as_slice(), b"GB18030", b"ISO-8859-17", b"unknown"] {
            assert!(!excludes_emoji(codeset));
        }
    }
}
