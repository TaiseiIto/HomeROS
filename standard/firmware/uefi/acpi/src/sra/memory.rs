use {
    super::Header,
    core::fmt::{Debug, Formatter, Result},
};

/// # References
/// * [Memory Affinity Structure](https://uefi.org/specs/ACPI/6.6/05_ACPI_Software_Programming_Model.html#memory-affinity-structure)
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Affinity {
    header: Header,
    proximity_domain: u32,
    reserved0: u16,
    base_address: u64,
    length: u64,
    reserved1: u32,
    flags: FlagsRaw,
    reserved2: u64,
}

impl Affinity {
    fn get_flags(&self) -> Flags {
        self.flags().into()
    }
}

impl Debug for Affinity {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Affinith")
            .field("header", &self.header())
            .field("proximity_domain", &self.proximity_domain())
            .field("base_address", &self.base_address())
            .field("length", &self.length())
            .field("flags", &self.get_flags())
            .finish()
    }
}

#[io::register]
struct Flags {
    enabled: bool,
    hot_pluggable: bool,
    non_volatile: bool,
    specific_purpose: [bool; 29],
}
