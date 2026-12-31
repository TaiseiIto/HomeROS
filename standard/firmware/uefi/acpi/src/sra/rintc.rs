use {
    super::Header,
    core::fmt::{Debug, Formatter, Result},
};

/// # References
/// * [RINTC Affinity Structure](https://uefi.org/specs/ACPI/6.6/05_ACPI_Software_Programming_Model.html#rintc-affinity-structure)
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Affinity {
    header: Header,
    reserved: u16,
    proximity_domain: u32,
    acpi_processor_uid: u32,
    flags: FlagsRaw,
    clock_domain: u32,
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
            .field("acpi_processor_uid", &self.acpi_processor_uid())
            .field("flags", &self.get_flags())
            .field("clock_domain", &self.clock_domain())
            .finish()
    }
}

#[io::register]
struct Flags {
    enabled: bool,
    __: [bool; 31],
}
