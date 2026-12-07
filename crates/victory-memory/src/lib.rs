//! Safe, bounded guest virtual memory for the iPadOS runtime.
//!
//! Guest addresses are integer offsets in a modeled address space. They are
//! never converted to host pointers. Each access must fit wholly inside one
//! mapped region and satisfy that region's permissions.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GuestAddress(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryPermissions {
    pub read: bool,
    pub write: bool,
    pub execute: bool,
}

impl MemoryPermissions {
    pub const READ_ONLY: Self = Self { read: true, write: false, execute: false };
    pub const READ_WRITE: Self = Self { read: true, write: true, execute: false };
    pub const READ_EXECUTE: Self = Self { read: true, write: false, execute: true };
    pub const READ_WRITE_EXECUTE: Self = Self { read: true, write: true, execute: true };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryAccess {
    Read,
    Write,
    Execute,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryError {
    EmptyRegion,
    AddressOverflow,
    RegionOverlap,
    RegionNotFound,
    UnmappedAddress,
    AccessDenied(MemoryAccess),
    CrossRegionAccess,
    HostSizeOverflow,
}

impl fmt::Display for MemoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRegion => write!(f, "guest memory region must not be empty"),
            Self::AddressOverflow => write!(f, "guest address range overflow"),
            Self::RegionOverlap => write!(f, "guest memory regions must not overlap"),
            Self::RegionNotFound => write!(f, "guest memory region was not found"),
            Self::UnmappedAddress => write!(f, "guest address is not mapped"),
            Self::AccessDenied(access) => write!(f, "guest memory {access:?} permission denied"),
            Self::CrossRegionAccess => write!(f, "access crosses a guest memory region boundary"),
            Self::HostSizeOverflow => write!(f, "guest range cannot fit in host addressable size"),
        }
    }
}

impl std::error::Error for MemoryError {}

#[derive(Debug, Clone)]
struct MemoryRegion {
    bytes: Vec<u8>,
    permissions: MemoryPermissions,
    end: u64,
}

/// A sparse guest address space backed by ordinary, bounds-checked host buffers.
#[derive(Debug, Default, Clone)]
pub struct GuestMemory {
    regions: BTreeMap<u64, MemoryRegion>,
}

impl GuestMemory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn region_count(&self) -> usize {
        self.regions.len()
    }

    pub fn map_zeroed(
        &mut self,
        base: GuestAddress,
        size: usize,
        permissions: MemoryPermissions,
    ) -> Result<(), MemoryError> {
        if size == 0 {
            return Err(MemoryError::EmptyRegion);
        }
        let size_u64 = u64::try_from(size).map_err(|_| MemoryError::HostSizeOverflow)?;
        let end = base.0.checked_add(size_u64).ok_or(MemoryError::AddressOverflow)?;

        if let Some((&previous_base, previous)) = self.regions.range(..=base.0).next_back() {
            let _ = previous_base;
            if previous.end > base.0 {
                return Err(MemoryError::RegionOverlap);
            }
        }
        if let Some((&next_base, _)) = self.regions.range(base.0..).next() {
            if next_base < end {
                return Err(MemoryError::RegionOverlap);
            }
        }

        self.regions.insert(base.0, MemoryRegion {
            bytes: vec![0; size],
            permissions,
            end,
        });
        Ok(())
    }

    pub fn map_bytes(
        &mut self,
        base: GuestAddress,
        bytes: Vec<u8>,
        permissions: MemoryPermissions,
    ) -> Result<(), MemoryError> {
        if bytes.is_empty() {
            return Err(MemoryError::EmptyRegion);
        }
        let size_u64 = u64::try_from(bytes.len()).map_err(|_| MemoryError::HostSizeOverflow)?;
        let end = base.0.checked_add(size_u64).ok_or(MemoryError::AddressOverflow)?;
        if let Some((_, previous)) = self.regions.range(..=base.0).next_back() {
            if previous.end > base.0 {
                return Err(MemoryError::RegionOverlap);
            }
        }
        if let Some((&next_base, _)) = self.regions.range(base.0..).next() {
            if next_base < end {
                return Err(MemoryError::RegionOverlap);
            }
        }
        self.regions.insert(base.0, MemoryRegion { bytes, permissions, end });
        Ok(())
    }

    pub fn unmap(&mut self, base: GuestAddress) -> Result<(), MemoryError> {
        self.regions.remove(&base.0).map(|_| ()).ok_or(MemoryError::RegionNotFound)
    }

    pub fn protect(
        &mut self,
        base: GuestAddress,
        permissions: MemoryPermissions,
    ) -> Result<(), MemoryError> {
        let region = self.regions.get_mut(&base.0).ok_or(MemoryError::RegionNotFound)?;
        region.permissions = permissions;
        Ok(())
    }

    pub fn read(&self, address: GuestAddress, output: &mut [u8]) -> Result<(), MemoryError> {
        let (region, offset) = self.locate(address, output.len(), MemoryAccess::Read)?;
        output.copy_from_slice(&region.bytes[offset..offset + output.len()]);
        Ok(())
    }

    pub fn write(&mut self, address: GuestAddress, input: &[u8]) -> Result<(), MemoryError> {
        let (region, offset) = self.locate_mut(address, input.len(), MemoryAccess::Write)?;
        region.bytes[offset..offset + input.len()].copy_from_slice(input);
        Ok(())
    }

    /// Fetch bytes only from a region marked executable.
    pub fn fetch(&self, address: GuestAddress, output: &mut [u8]) -> Result<(), MemoryError> {
        let (region, offset) = self.locate(address, output.len(), MemoryAccess::Execute)?;
        output.copy_from_slice(&region.bytes[offset..offset + output.len()]);
        Ok(())
    }

    pub fn read_u32_le(&self, address: GuestAddress) -> Result<u32, MemoryError> {
        let mut bytes = [0; 4];
        self.read(address, &mut bytes)?;
        Ok(u32::from_le_bytes(bytes))
    }

    pub fn read_u64_le(&self, address: GuestAddress) -> Result<u64, MemoryError> {
        let mut bytes = [0; 8];
        self.read(address, &mut bytes)?;
        Ok(u64::from_le_bytes(bytes))
    }

    pub fn write_u32_le(&mut self, address: GuestAddress, value: u32) -> Result<(), MemoryError> {
        self.write(address, &value.to_le_bytes())
    }

    pub fn write_u64_le(&mut self, address: GuestAddress, value: u64) -> Result<(), MemoryError> {
        self.write(address, &value.to_le_bytes())
    }

    fn locate(
        &self,
        address: GuestAddress,
        length: usize,
        access: MemoryAccess,
    ) -> Result<(&MemoryRegion, usize), MemoryError> {
        let region = self.regions.range(..=address.0).next_back()
            .map(|(_, region)| region).ok_or(MemoryError::UnmappedAddress)?;
        let offset_u64 = address.0.checked_sub(region.end - region.bytes.len() as u64)
            .ok_or(MemoryError::UnmappedAddress)?;
        let offset = usize::try_from(offset_u64).map_err(|_| MemoryError::HostSizeOverflow)?;
        let end_offset = offset.checked_add(length).ok_or(MemoryError::AddressOverflow)?;
        if end_offset > region.bytes.len() {
            return Err(if address.0 >= region.end { MemoryError::UnmappedAddress } else { MemoryError::CrossRegionAccess });
        }
        let allowed = match access {
            MemoryAccess::Read => region.permissions.read,
            MemoryAccess::Write => region.permissions.write,
            MemoryAccess::Execute => region.permissions.execute,
        };
        if !allowed {
            return Err(MemoryError::AccessDenied(access));
        }
        Ok((region, offset))
    }

    fn locate_mut(
        &mut self,
        address: GuestAddress,
        length: usize,
        access: MemoryAccess,
    ) -> Result<(&mut MemoryRegion, usize), MemoryError> {
        let (&base, _) = self.regions.range(..=address.0).next_back()
            .ok_or(MemoryError::UnmappedAddress)?;
        let region = self.regions.get_mut(&base).ok_or(MemoryError::UnmappedAddress)?;
        let offset_u64 = address.0.checked_sub(base).ok_or(MemoryError::UnmappedAddress)?;
        let offset = usize::try_from(offset_u64).map_err(|_| MemoryError::HostSizeOverflow)?;
        let end_offset = offset.checked_add(length).ok_or(MemoryError::AddressOverflow)?;
        if end_offset > region.bytes.len() {
            return Err(if address.0 >= region.end { MemoryError::UnmappedAddress } else { MemoryError::CrossRegionAccess });
        }
        if access == MemoryAccess::Write && !region.permissions.write {
            return Err(MemoryError::AccessDenied(access));
        }
        Ok((region, offset))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: GuestAddress = GuestAddress(0x1_0000);

    #[test]
    fn maps_reads_and_writes_guest_memory() {
        let mut memory = GuestMemory::new();
        memory.map_zeroed(BASE, 32, MemoryPermissions::READ_WRITE).unwrap();
        memory.write_u64_le(BASE, 0x8877_6655_4433_2211).unwrap();
        assert_eq!(memory.read_u64_le(BASE).unwrap(), 0x8877_6655_4433_2211);
    }

    #[test]
    fn rejects_overlapping_regions_but_allows_adjacent_regions() {
        let mut memory = GuestMemory::new();
        memory.map_zeroed(BASE, 16, MemoryPermissions::READ_WRITE).unwrap();
        assert_eq!(memory.map_zeroed(GuestAddress(BASE.0 + 8), 16, MemoryPermissions::READ_WRITE), Err(MemoryError::RegionOverlap));
        memory.map_zeroed(GuestAddress(BASE.0 + 16), 16, MemoryPermissions::READ_WRITE).unwrap();
        assert_eq!(memory.region_count(), 2);
    }

    #[test]
    fn enforces_read_write_and_execute_permissions() {
        let mut memory = GuestMemory::new();
        memory.map_bytes(BASE, vec![0x90, 0xC3], MemoryPermissions::READ_EXECUTE).unwrap();
        let mut bytes = [0; 2];
        memory.fetch(BASE, &mut bytes).unwrap();
        assert_eq!(bytes, [0x90, 0xC3]);
        assert_eq!(memory.write(BASE, &[0xCC]), Err(MemoryError::AccessDenied(MemoryAccess::Write)));
        assert_eq!(memory.read(BASE, &mut bytes), Ok(()));
        memory.protect(BASE, MemoryPermissions::READ_ONLY).unwrap();
        assert_eq!(memory.fetch(BASE, &mut bytes), Err(MemoryError::AccessDenied(MemoryAccess::Execute)));
    }

    #[test]
    fn rejects_unmapped_and_cross_region_accesses() {
        let mut memory = GuestMemory::new();
        memory.map_zeroed(BASE, 4, MemoryPermissions::READ_WRITE).unwrap();
        let mut bytes = [0; 2];
        assert_eq!(memory.read(GuestAddress(BASE.0 + 4), &mut bytes), Err(MemoryError::UnmappedAddress));
        assert_eq!(memory.read(GuestAddress(BASE.0 + 3), &mut bytes), Err(MemoryError::CrossRegionAccess));
    }

    #[test]
    fn rejects_empty_and_overflowing_regions() {
        let mut memory = GuestMemory::new();
        assert_eq!(memory.map_zeroed(BASE, 0, MemoryPermissions::READ_WRITE), Err(MemoryError::EmptyRegion));
        assert_eq!(memory.map_zeroed(GuestAddress(u64::MAX - 1), 4, MemoryPermissions::READ_WRITE), Err(MemoryError::AddressOverflow));
    }

    #[test]
    fn unmaps_only_exact_region_bases() {
        let mut memory = GuestMemory::new();
        memory.map_zeroed(BASE, 8, MemoryPermissions::READ_WRITE).unwrap();
        assert_eq!(memory.unmap(GuestAddress(BASE.0 + 1)), Err(MemoryError::RegionNotFound));
        memory.unmap(BASE).unwrap();
        assert_eq!(memory.region_count(), 0);
    }
}
