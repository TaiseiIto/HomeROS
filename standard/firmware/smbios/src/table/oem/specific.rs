use {
    crate::Header,
    core::{marker::PhantomData, mem::size_of, slice::from_raw_parts},
};

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 6.1.2 Structure header format Table 3 - Structure header format description (Type 128 through 255)
#[derive(packed::Accessor, table::Table)]
#[print(get_data, strings)]
#[repr(C, packed)]
pub struct Table {
    header: Header,
    data: PhantomData<u8>,
}

impl Table {
    fn get_data(&self) -> &[u8] {
        unsafe {
            from_raw_parts(
                &self.data as *const PhantomData<u8> as *const u8,
                self.header().size() - size_of::<Self>(),
            )
        }
    }
}
