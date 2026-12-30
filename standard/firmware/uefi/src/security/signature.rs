use {
    crate::Guid,
    core::{
        fmt::{Debug, Formatter, Result},
        marker::PhantomData,
        slice::from_raw_parts,
    },
};

/// # References
/// * [EFI_SIGNATURE_LIST](https://uefi.org/specs/UEFI/2.11/32_Secure_Boot_and_Driver_Signing.html#efi-signature-data)
/// # TODO
/// * Add all fields.
#[repr(C)]
pub struct List {
    typ: Guid,
    list_size: u32,
    header_size: u32,
    size: u32,
    header: PhantomData<u8>,
}

impl List {
    fn header(&self) -> &[u8] {
        unsafe {
            from_raw_parts(
                &self.header as *const PhantomData<u8> as *const u8,
                self.header_size as usize,
            )
        }
    }
}

impl Debug for List {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("List")
            .field("typ", &self.typ)
            .field("list_size", &self.list_size)
            .field("header_size", &self.header_size)
            .field("size", &self.size)
            .field("header", &self.header())
            .finish()
    }
}

struct Data {
    owner: Guid,
    data: PhantomData<u8>,
}
