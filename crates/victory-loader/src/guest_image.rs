//! Portable PE32+ image mapping for the iPadOS guest address space.
//! Creates bounded guest memory only; it never executes guest code or TLS callbacks.
use victory_memory::{GuestAddress, GuestMemory, MemoryPermissions};
use victory_pe::{layout::{self, dir}, ExportInfo, ImageInfo, ImportSymbol, PeError};

#[derive(Debug, thiserror::Error)]
pub enum GuestImageError {
    #[error(transparent)] Pe(#[from] PeError),
    #[error(transparent)] Memory(#[from] victory_memory::MemoryError),
    #[error("malformed PE image: {0}")] Malformed(&'static str),
    #[error("unsupported base relocation type {0}")] UnsupportedRelocation(u16),
    #[error("image requires relocation but has no relocation table")] RelocationsMissing,
    #[error("import resolver failed for {module}!{symbol}")] ImportUnresolved { module: String, symbol: String },
    #[error("guest address arithmetic overflow")] AddressOverflow,
}

/// Returns guest virtual addresses, never host pointers.
pub trait GuestImportResolver {
    fn resolve(&self, module: &str, symbol: &ImportSymbol) -> Option<u64>;
}

#[derive(Debug, Clone)]
pub struct GuestImage {
    pub base: GuestAddress,
    pub entry_point: Option<GuestAddress>,
    pub exports: Vec<ExportInfo>,
    /// Metadata only. TLS callbacks are deliberately not invoked.
    pub tls_callbacks: Vec<GuestAddress>,
    pub info: ImageInfo,
    pub memory: GuestMemory,
}

/// Maps a PE32+ image, applies DIR64 relocations and binds normal/delay imports.
/// Guest execution and Windows/Xbox API emulation are separate future work.
pub fn map_image(file: &[u8], base: GuestAddress, resolver: &impl GuestImportResolver) -> Result<GuestImage, GuestImageError> {
    let info = ImageInfo::parse(file)?;
    let size = usize::try_from(info.size_of_image).map_err(|_| GuestImageError::AddressOverflow)?;
    if size == 0 { return Err(GuestImageError::Malformed("SizeOfImage is zero")); }

    let opt = layout::optional_header_offset(file).ok_or(GuestImageError::Malformed("optional header missing"))?;
    let headers_size = layout::read_u32(file, opt + 60).ok_or(GuestImageError::Malformed("SizeOfHeaders missing"))? as usize;
    if headers_size == 0 || headers_size > size || headers_size > file.len() {
        return Err(GuestImageError::Malformed("headers exceed image bounds"));
    }

    // Validate every section before allocating guest memory. Each PE region is
    // mapped independently so final guest permissions can match section flags.
    let mut section_ranges = Vec::with_capacity(info.sections.len());
    let mut raw_ranges = Vec::with_capacity(info.sections.len());
    for section in &info.sections {
        let virtual_len = section.virtual_size.max(section.file_size) as usize;
        let start = section.rva as usize;
        let end = start.checked_add(virtual_len).ok_or(GuestImageError::AddressOverflow)?;
        if end > size { return Err(GuestImageError::Malformed("section exceeds SizeOfImage")); }
        if virtual_len != 0 {
            if start < headers_size { return Err(GuestImageError::Malformed("section overlaps PE headers")); }
            section_ranges.push((start, end));
        }

        let raw_start = section.file_offset as usize;
        let raw_end = raw_start.checked_add(section.file_size as usize).ok_or(GuestImageError::AddressOverflow)?;
        if raw_end > file.len() { return Err(GuestImageError::Malformed("section raw data exceeds file")); }
        if section.file_size != 0 {
            if raw_start < headers_size { return Err(GuestImageError::Malformed("section raw data overlaps PE headers")); }
            raw_ranges.push((raw_start, raw_end));
        }
    }
    section_ranges.sort_unstable_by_key(|range| range.0);
    if section_ranges.windows(2).any(|pair| pair[0].1 > pair[1].0) {
        return Err(GuestImageError::Malformed("virtual sections overlap"));
    }
    raw_ranges.sort_unstable_by_key(|range| range.0);
    if raw_ranges.windows(2).any(|pair| pair[0].1 > pair[1].0) {
        return Err(GuestImageError::Malformed("section raw data overlaps"));
    }
    if info.entry_rva != 0 && !info.sections.iter().any(|section| {
        section.characteristics & 0x2000_0000 != 0
            && info.entry_rva >= section.rva
            && info.entry_rva < section.rva.saturating_add(section.virtual_size.max(section.file_size))
    }) {
        return Err(GuestImageError::Malformed("entry point is not inside an executable section"));
    }

    let mut memory = GuestMemory::new();
    memory.map_zeroed(base, headers_size, MemoryPermissions::READ_WRITE)?;
    memory.write(base, &file[..headers_size])?;

    for section in &info.sections {
        let virtual_len = section.virtual_size.max(section.file_size) as usize;
        if virtual_len == 0 { continue; }
        let address = GuestAddress(base.0.checked_add(section.rva as u64).ok_or(GuestImageError::AddressOverflow)?);
        memory.map_zeroed(address, virtual_len, MemoryPermissions::READ_WRITE)?;
        if section.file_size != 0 {
            let raw_start = section.file_offset as usize;
            let raw_end = raw_start + section.file_size as usize;
            memory.write(address, &file[raw_start..raw_end])?;
        }
    }

    // Relocations and import fixups must happen before read-only / RX
    // protections are applied.
    apply_relocations(file, &info, base, &mut memory)?;
    bind_imports(&info, &info.imports, base, &mut memory, resolver)?;
    bind_imports(&info, &info.delay_imports, base, &mut memory, resolver)?;

    memory.protect(base, MemoryPermissions::READ_ONLY)?;
    for section in &info.sections {
        let virtual_len = section.virtual_size.max(section.file_size);
        if virtual_len == 0 { continue; }
        let permissions = MemoryPermissions {
            read: section.characteristics & 0x4000_0000 != 0,
            write: section.characteristics & 0x8000_0000 != 0,
            execute: section.characteristics & 0x2000_0000 != 0,
        };
        let address = GuestAddress(base.0.checked_add(section.rva as u64).ok_or(GuestImageError::AddressOverflow)?);
        memory.protect(address, permissions)?;
    }

    let entry_point = if info.entry_rva == 0 { None } else {
        Some(GuestAddress(base.0.checked_add(info.entry_rva as u64).ok_or(GuestImageError::AddressOverflow)?))
    };
    let tls_callbacks = info.tls.as_ref().map(|tls| tls.callback_rvas.iter()
        .filter_map(|rva| base.0.checked_add(*rva as u64).map(GuestAddress)).collect()).unwrap_or_default();
    Ok(GuestImage { base, entry_point, exports: info.exports.clone(), tls_callbacks, info, memory })
}

fn bind_imports(info: &ImageInfo, modules: &[victory_pe::ImportModule], base: GuestAddress,
    memory: &mut GuestMemory, resolver: &impl GuestImportResolver) -> Result<(), GuestImageError> {
    for module in modules {
        for entry in &module.entries {
            let value = resolver.resolve(&module.dll, &entry.symbol).ok_or_else(|| GuestImageError::ImportUnresolved {
                module: module.dll.clone(), symbol: entry.symbol.to_string()
            })?;
            if entry.iat_slot_rva.checked_add(8).is_none_or(|end| end > info.size_of_image) {
                return Err(GuestImageError::Malformed("IAT slot outside image"));
            }
            let address = GuestAddress(base.0.checked_add(entry.iat_slot_rva as u64).ok_or(GuestImageError::AddressOverflow)?);
            memory.write_u64_le(address, value)?;
        }
    }
    Ok(())
}

fn apply_relocations(file: &[u8], info: &ImageInfo, base: GuestAddress, memory: &mut GuestMemory) -> Result<(), GuestImageError> {
    let delta = i128::from(base.0) - i128::from(info.image_base);
    if delta == 0 { return Ok(()); }
    let directory = layout::data_directory_offset(file, dir::BASERELOC).ok_or(GuestImageError::RelocationsMissing)?;
    let rva = layout::read_u32(file, directory).ok_or(GuestImageError::Malformed("relocation RVA missing"))?;
    let size = layout::read_u32(file, directory + 4).ok_or(GuestImageError::Malformed("relocation size missing"))? as usize;
    let start = info.rva_to_file_offset(rva).ok_or(GuestImageError::Malformed("relocation table is not file-backed"))? as usize;
    let end = start.checked_add(size).filter(|end| *end <= file.len()).ok_or(GuestImageError::Malformed("relocation table exceeds file"))?;
    let mut at = start;
    while at < end {
        if at + 8 > end { return Err(GuestImageError::Malformed("truncated relocation block")); }
        let page = layout::read_u32(file, at).ok_or(GuestImageError::Malformed("bad relocation page"))?;
        let block_size = layout::read_u32(file, at + 4).ok_or(GuestImageError::Malformed("bad relocation block size"))? as usize;
        if block_size < 8 || block_size % 2 != 0 || at.checked_add(block_size).is_none_or(|v| v > end) {
            return Err(GuestImageError::Malformed("invalid relocation block size"));
        }
        for pos in (at + 8..at + block_size).step_by(2) {
            let raw = u16::from_le_bytes([file[pos], file[pos + 1]]);
            let kind = raw >> 12;
            let target = page.checked_add(u32::from(raw & 0x0fff)).ok_or(GuestImageError::AddressOverflow)?;
            match kind {
                0 => {},
                10 => {
                    if target.checked_add(8).is_none_or(|v| v > info.size_of_image) {
                        return Err(GuestImageError::Malformed("DIR64 target outside image"));
                    }
                    let address = GuestAddress(base.0.checked_add(target as u64).ok_or(GuestImageError::AddressOverflow)?);
                    let old = memory.read_u64_le(address)?;
                    let value = u64::try_from(i128::from(old) + delta).map_err(|_| GuestImageError::AddressOverflow)?;
                    memory.write_u64_le(address, value)?;
                },
                other => return Err(GuestImageError::UnsupportedRelocation(other)),
            }
        }
        at += block_size;
    }
    Ok(())
}


#[cfg(test)]
mod tests {
    use super::*;
    use victory_memory::{MemoryAccess, MemoryError};

    struct NoImports;
    impl GuestImportResolver for NoImports {
        fn resolve(&self, _module: &str, _symbol: &ImportSymbol) -> Option<u64> { None }
    }

    fn synthetic_pe(section_rva: u32, entry_rva: u32, characteristics: u32, virtual_size: u32) -> Vec<u8> {
        let mut data = vec![0u8; 0x400];
        data[0..2].copy_from_slice(b"MZ");
        data[0x3C..0x40].copy_from_slice(&0x40u32.to_le_bytes());
        data[0x40..0x44].copy_from_slice(b"PE\0\0");
        data[0x44..0x46].copy_from_slice(&0x8664u16.to_le_bytes());
        data[0x46..0x48].copy_from_slice(&1u16.to_le_bytes());
        data[0x54..0x56].copy_from_slice(&240u16.to_le_bytes());
        data[0x56..0x58].copy_from_slice(&0x2022u16.to_le_bytes());

        let optional = 0x58;
        data[optional..optional + 2].copy_from_slice(&0x20Bu16.to_le_bytes());
        data[optional + 16..optional + 20].copy_from_slice(&entry_rva.to_le_bytes());
        data[optional + 24..optional + 32].copy_from_slice(&0x1_8000_0000u64.to_le_bytes());
        data[optional + 32..optional + 36].copy_from_slice(&0x1000u32.to_le_bytes());
        data[optional + 36..optional + 40].copy_from_slice(&0x200u32.to_le_bytes());
        data[optional + 56..optional + 60].copy_from_slice(&0x2000u32.to_le_bytes());
        data[optional + 60..optional + 64].copy_from_slice(&0x200u32.to_le_bytes());
        data[optional + 108..optional + 112].copy_from_slice(&16u32.to_le_bytes());

        let section = optional + 240;
        data[section..section + 5].copy_from_slice(b".text");
        data[section + 8..section + 12].copy_from_slice(&virtual_size.to_le_bytes());
        data[section + 12..section + 16].copy_from_slice(&section_rva.to_le_bytes());
        data[section + 16..section + 20].copy_from_slice(&0x200u32.to_le_bytes());
        data[section + 20..section + 24].copy_from_slice(&0x200u32.to_le_bytes());
        data[section + 36..section + 40].copy_from_slice(&characteristics.to_le_bytes());
        data[0x200] = 0x90;
        data[0x201] = 0xC3;
        data
    }

    const BASE: GuestAddress = GuestAddress(0x1_8000_0000);

    #[test]
    fn maps_headers_and_sections_with_final_permissions() {
        let file = synthetic_pe(0x1000, 0x1000, 0x6000_0020, 0x200);
        let mut image = map_image(&file, BASE, &NoImports).unwrap();
        assert_eq!(image.entry_point, Some(GuestAddress(BASE.0 + 0x1000)));

        let mut code = [0u8; 2];
        image.memory.fetch(GuestAddress(BASE.0 + 0x1000), &mut code).unwrap();
        assert_eq!(code, [0x90, 0xC3]);
        assert_eq!(
            image.memory.write(GuestAddress(BASE.0 + 0x1000), &[0xCC]),
            Err(MemoryError::AccessDenied(MemoryAccess::Write))
        );
        assert_eq!(
            image.memory.write(BASE, &[0]),
            Err(MemoryError::AccessDenied(MemoryAccess::Write))
        );
    }

    #[test]
    fn zero_fills_virtual_tail_and_keeps_data_writable() {
        let file = synthetic_pe(0x1000, 0, 0xC000_0040, 0x400);
        let mut image = map_image(&file, BASE, &NoImports).unwrap();
        let mut tail = [0xFF; 4];
        image.memory.read(GuestAddress(BASE.0 + 0x1200), &mut tail).unwrap();
        assert_eq!(tail, [0; 4]);
        image.memory.write(GuestAddress(BASE.0 + 0x1200), &[1, 2, 3, 4]).unwrap();
    }

    #[test]
    fn rejects_sections_overlapping_headers() {
        let file = synthetic_pe(0x100, 0, 0x6000_0020, 0x200);
        assert!(matches!(
            map_image(&file, BASE, &NoImports),
            Err(GuestImageError::Malformed("section overlaps PE headers"))
        ));
    }

    #[test]
    fn rejects_entry_point_in_non_executable_section() {
        let file = synthetic_pe(0x1000, 0x1000, 0x4000_0040, 0x200);
        assert!(matches!(
            map_image(&file, BASE, &NoImports),
            Err(GuestImageError::Malformed("entry point is not inside an executable section"))
        ));
    }
}
