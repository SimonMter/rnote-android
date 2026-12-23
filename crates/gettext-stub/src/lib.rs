//! Untranslated replacement for the parts of `gettext-rs` that Rnote uses.
//! Used on Android, which has no system gettext.

use std::path::PathBuf;

pub enum LocaleCategory {
    LcAll,
}

pub fn gettext<T: Into<String>>(msgid: T) -> String {
    msgid.into()
}

pub fn pgettext<C: Into<String>, T: Into<String>>(_context: C, msgid: T) -> String {
    msgid.into()
}

pub fn setlocale<T: Into<Vec<u8>>>(_category: LocaleCategory, _locale: T) -> Option<Vec<u8>> {
    None
}

pub fn bindtextdomain<D: Into<Vec<u8>>, P: Into<PathBuf>>(
    _domain: D,
    _dir: P,
) -> std::io::Result<()> {
    Ok(())
}

pub fn bind_textdomain_codeset<D: Into<Vec<u8>>, C: Into<String>>(
    _domain: D,
    _codeset: C,
) -> std::io::Result<()> {
    Ok(())
}

pub fn textdomain<T: Into<Vec<u8>>>(_domain: T) -> std::io::Result<()> {
    Ok(())
}
