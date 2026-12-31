use {
    super::Header,
    core::{
        fmt::{Debug, Formatter, Result},
        marker::PhantomData,
        mem::offset_of,
    },
};

/// # References
/// * [System Resource Affinity Table (SRAT)](https://uefi.org/specs/ACPI/6.6/05_ACPI_Software_Programming_Model.html#system-resource-affinity-table-srat)
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Table {
    header: Header,
    reserved: [u8; 12],
    structures: PhantomData<u8>,
}

impl Table {
    fn get_structures(&self) -> &[u8] {
        &self.header.bytes()[offset_of!(Self, structures)..]
    }
}

impl Debug for Table {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Table")
            .field("header", &self.header)
            .field("structures", &self.get_structures())
            .finish()
    }
}

impl super::Table for Table {
    fn initialize(&self) {}
}
