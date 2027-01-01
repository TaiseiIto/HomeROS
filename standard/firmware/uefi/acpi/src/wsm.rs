use {
    super::Header,
    core::fmt::{Debug, Formatter, Result},
};

/// # References
/// * [WSMT](https://download.microsoft.com/download/1/8/A/18A21244-EB67-4538-BAA2-1A54E0E490B6/WSMT.docx)
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Table {
    header: Header,
    protection: FlagsRaw,
}

impl Table {
    fn get_protection(&self) -> Flags {
        self.protection().into()
    }
}

impl Debug for Table {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Table")
            .field("header", &self.header)
            .field("protection", &self.get_protection())
            .finish()
    }
}

impl super::Table for Table {
    fn initialize(&self) {}
}

#[io::register]
struct Flags {
    fixed_comm_buffers: bool,
    comm_buffer_nested_ptr_protection: bool,
    system_resource_protection: bool,
    __: [bool; 29],
}
