use {
    crate::Header,
    alloc::{string::String, vec::Vec},
};

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.12 OEM Strings (Type 11)
#[derive(packed::Accessor, table::Table)]
#[print(get_strings)]
#[repr(C, packed)]
pub struct Table {
    header: Header,
    count: u8,
}

impl Table {
    fn get_strings(&self) -> Vec<String> {
        self.header.strings().collect()
    }
}
