use {
    super::{super::Header, Flags, FlagsRaw},
    core::fmt::{Debug, Formatter, Result},
};

/// # References
/// * [Processro Local x2APIC Affinity Structure](https://uefi.org/specs/ACPI/6.6/05_ACPI_Software_Programming_Model.html#processor-local-x2apic-affinity-structure)
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Affinity {
    header: Header,
    reserved0: u16,
    proximity_domain: u32,
    id: u32,
    flags: FlagsRaw,
    clock_domain: u32,
    reserved1: u32,
}

impl Affinity {
    fn get_flags(&self) -> Flags {
        self.flags().into()
    }
}

impl Debug for Affinity {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Affinity")
            .field("header", &self.header())
            .field("proximity_domain", &self.proximity_domain())
            .field("id", &self.id())
            .field("flags", &self.get_flags())
            .field("clock_domain", &self.clock_domain())
            .finish()
    }
}
