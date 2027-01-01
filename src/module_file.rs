//! Recognizes command modules from file contents, without loading them.
//! Only 64-bit little-endian ELF, the format of the Linux build, is understood.

use crate::module_interface::{
    CMD_EXECUTE_SYMBOL, CMD_MARKER, CMD_MARKER_SYMBOL, DOSKEY_EXECUTE_SYMBOL, DOSKEY_MARKER,
    DOSKEY_MARKER_SYMBOL, HELP_EXECUTE_SYMBOL, HELP_MARKER, HELP_MARKER_SYMBOL,
    TREE_EXECUTE_SYMBOL, TREE_MARKER, TREE_MARKER_SYMBOL, XCOPY_EXECUTE_SYMBOL, XCOPY_MARKER,
    XCOPY_MARKER_SYMBOL,
};

const IDENTIFICATION: &[u8] = b"\x7fELF\x02\x01";
const SHARED_OBJECT: u16 = 3;
const DYNAMIC_SYMBOLS: u32 = 11;
const SYMBOL_SIZE: usize = 24;
const GLOBAL_DATA: u8 = 0x11;
const GLOBAL_FUNCTION: u8 = 0x12;
const UNDEFINED_SECTION: u16 = 0;
/// Section numbers from here on have special meanings.
const RESERVED_SECTIONS: u16 = 0xff00;

/// Whether the file exports the marker of this interface version and the method of `cmd`.
pub fn is_cmd(file: &[u8]) -> bool {
    recognize(file, CMD_MARKER_SYMBOL, CMD_EXECUTE_SYMBOL, &CMD_MARKER).unwrap_or(false)
}

/// Whether the file is the shipped HELP command module.
pub fn is_help(file: &[u8]) -> bool {
    recognize(file, HELP_MARKER_SYMBOL, HELP_EXECUTE_SYMBOL, &HELP_MARKER).unwrap_or(false)
}

pub fn is_tree(file: &[u8]) -> bool {
    recognize(file, TREE_MARKER_SYMBOL, TREE_EXECUTE_SYMBOL, &TREE_MARKER).unwrap_or(false)
}

pub fn is_doskey(file: &[u8]) -> bool {
    recognize(
        file,
        DOSKEY_MARKER_SYMBOL,
        DOSKEY_EXECUTE_SYMBOL,
        &DOSKEY_MARKER,
    )
    .unwrap_or(false)
}

pub fn is_xcopy(file: &[u8]) -> bool {
    recognize(
        file,
        XCOPY_MARKER_SYMBOL,
        XCOPY_EXECUTE_SYMBOL,
        &XCOPY_MARKER,
    )
    .unwrap_or(false)
}

/// `None` means that the file is not a well-formed ELF module.
fn recognize(
    file: &[u8],
    marker_symbol: &str,
    execute_symbol: &str,
    marker_bytes: &[u8],
) -> Option<bool> {
    if !file.starts_with(IDENTIFICATION) || read_u16(file, 16)? != SHARED_OBJECT {
        return Some(false);
    }
    let table = dynamic_symbol_table(file)?;
    let marker = table.find(marker_symbol, GLOBAL_DATA)?;
    let has_method = table.find(execute_symbol, GLOBAL_FUNCTION).is_some();
    Some(has_method && table.data(&marker, marker_bytes.len())? == marker_bytes)
}

struct Section {
    kind: u32,
    address: u64,
    offset: usize,
    size: usize,
    link: usize,
}

struct Symbol {
    section: u16,
    address: u64,
}

struct SymbolTable<'a> {
    file: &'a [u8],
    symbols: &'a [u8],
    names: &'a [u8],
}

impl SymbolTable<'_> {
    /// The symbol of this name and kind that the file defines itself.
    fn find(&self, name: &str, info: u8) -> Option<Symbol> {
        self.symbols
            .as_chunks::<SYMBOL_SIZE>()
            .0
            .iter()
            .find_map(|entry| {
                let section = read_u16(entry, 6)?;
                let defined = section != UNDEFINED_SECTION && section < RESERVED_SECTIONS;
                let start = read_u32(entry, 0)? as usize;
                let found = self.names.get(start..)?.split(|&byte| byte == 0).next()?;
                if entry[4] != info || !defined || found != name.as_bytes() {
                    return None;
                }
                Some(Symbol {
                    section,
                    address: read_u64(entry, 8)?,
                })
            })
    }

    /// The initial contents of a data symbol.
    fn data(&self, symbol: &Symbol, length: usize) -> Option<&[u8]> {
        let section = section(self.file, usize::from(symbol.section))?;
        let within = usize::try_from(symbol.address.checked_sub(section.address)?).ok()?;
        let contents = slice(self.file, section.offset, section.size)?;
        slice(contents, within, length)
    }
}

fn dynamic_symbol_table(file: &[u8]) -> Option<SymbolTable<'_>> {
    let count = usize::from(read_u16(file, 0x3c)?);
    let symbols = (0..count)
        .filter_map(|index| section(file, index))
        .find(|section| section.kind == DYNAMIC_SYMBOLS)?;
    let names = section(file, symbols.link)?;
    Some(SymbolTable {
        file,
        symbols: slice(file, symbols.offset, symbols.size)?,
        names: slice(file, names.offset, names.size)?,
    })
}

fn section(file: &[u8], index: usize) -> Option<Section> {
    let table = usize::try_from(read_u64(file, 0x28)?).ok()?;
    let entry_size = usize::from(read_u16(file, 0x3a)?);
    let start = table.checked_add(index.checked_mul(entry_size)?)?;
    let header = slice(file, start, entry_size)?;
    Some(Section {
        kind: read_u32(header, 4)?,
        address: read_u64(header, 16)?,
        offset: usize::try_from(read_u64(header, 24)?).ok()?,
        size: usize::try_from(read_u64(header, 32)?).ok()?,
        link: read_u32(header, 40)? as usize,
    })
}

fn slice(bytes: &[u8], start: usize, length: usize) -> Option<&[u8]> {
    bytes.get(start..start.checked_add(length)?)
}

fn read_u16(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(slice(bytes, at, 2)?.try_into().ok()?))
}

fn read_u32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(slice(bytes, at, 4)?.try_into().ok()?))
}

fn read_u64(bytes: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(slice(bytes, at, 8)?.try_into().ok()?))
}
