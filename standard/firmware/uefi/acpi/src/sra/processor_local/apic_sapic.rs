use {
    super::super::Header,
    alloc::vec::Vec,
    core::{
        fmt::{Debug, Formatter, Result},
        iter::once,
    },
};

/// # References
/// * [Processro Local APIC/SAPIC Affinity Structure](https://uefi.org/specs/ACPI/6.6/05_ACPI_Software_Programming_Model.html#processor-local-apic-sapic-affinity-structure)
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Affinity {
    header: Header,
    proximity_domain_0: u8,
    apic_id: u8,
    flags: FlagsRaw,
    local_sapic_eid: u8,
    proximity_domain_1: [u8; 3],
    clock_domain: u32,
}

impl Affinity {
    fn get_flags(&self) -> Flags {
        self.flags().into()
    }

    fn get_proximity_domain(&self) -> u32 {
        let proximity_domain: Vec<u8> = once(self.proximity_domain_0())
            .chain(self.proximity_domain_1().into_iter())
            .collect();
        u32::from_le_bytes(proximity_domain.try_into().unwrap())
    }
}

impl Debug for Affinity {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Affinity")
            .field("header", &self.header())
            .field("proximity_domain", &self.get_proximity_domain())
            .field("apic_id", &self.apic_id())
            .field("flags", &self.get_flags())
            .field("local_sapic_eid", &self.local_sapic_eid())
            .field("clock_domain", &self.clock_domain())
            .finish()
    }
}

impl super::super::Affinity for Affinity {}

#[io::register]
struct Flags {
    enabled: bool,
    __: [bool; 31],
}
