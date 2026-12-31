use {
    super::Header,
    core::fmt::{Debug, Formatter, Result},
};

/// # References
/// * [GIC Interrupt Translation Service (ITS) Affinity Structure](https://uefi.org/specs/ACPI/6.6/05_ACPI_Software_Programming_Model.html#gic-interrupt-translation-service-its-affinity-structure)
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Affinity {
    header: Header,
    proximity_domain: u32,
    reserved: u16,
    id: u32,
}

impl Debug for Affinity {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Affinity")
            .field("header", &self.header())
            .field("proximity_domain", &self.proximity_domain())
            .field("id", &self.id())
            .finish()
    }
}
