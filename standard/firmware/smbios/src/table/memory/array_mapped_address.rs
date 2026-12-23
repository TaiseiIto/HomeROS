use crate::Header;

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.20 Memory Array Mapped Address (Type 19)
#[derive(packed::Accessor, table::Table)]
#[repr(C, packed)]
pub struct Table {
    header: Header,
    starting_address: u32,
    ending_address: u32,
    memory_array_handle: u16,
    partition_width: u8,
    extended_starting_address: u64,
    extended_ending_address: u64,
}
