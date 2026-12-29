use {
    super::Header,
    alloc::vec::Vec,
    core::fmt::{Debug, Formatter, Result},
};

/// # References
/// * [Extended System Description TAble (XSDT)](https://uefi.org/specs/ACPI/6.6/05_ACPI_Software_Programming_Model.html#extended-system-description-table-xsdt)
#[repr(C, packed)]
pub struct Table {
    header: Header,
}

impl Table {
    fn entries(&self) -> Vec<&dyn super::Table> {
        self.header
            .body()
            .iter()
            .copied()
            .array_chunks()
            .map(|entry| {
                let header: usize = u64::from_le_bytes(entry) as usize;
                let header: *const Header = header as *const Header;
                unsafe { &*header }.table()
            })
            .collect()
    }

    fn initialize(&self) {
        for table in self.entries() {
            table.initialize();
        }
    }
}

impl Debug for Table {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Table")
            .field("header", &self.header)
            .field("entries", &self.entries())
            .finish()
    }
}

impl super::Table for Table {
    fn initialize(&self) {}
}
