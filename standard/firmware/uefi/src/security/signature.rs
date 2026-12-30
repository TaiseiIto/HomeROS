use {
    crate::Guid,
    alloc::vec::Vec,
    core::{
        fmt::{Debug, Formatter, Result},
        marker::PhantomData,
        mem::{offset_of, size_of},
        slice::from_raw_parts,
    },
};

/// # References
/// * [EFI_SIGNATURE_LIST](https://uefi.org/specs/UEFI/2.11/32_Secure_Boot_and_Driver_Signing.html#efi-signature-data)
#[repr(C)]
pub struct List {
    typ: Guid,
    list_size: u32,
    header_size: u32,
    size: u32,
    header: PhantomData<u8>,
}

impl List {
    fn data(&self) -> Vec<Data<'_>> {
        let header_size: usize = self.header().len();
        unsafe {
            from_raw_parts(
                (&self.header as *const PhantomData<u8> as *const u8).byte_add(header_size),
                (self.list_size as usize) - offset_of!(Self, header) - header_size,
            )
        }
        .chunks(self.size as usize)
        .map(Data)
        .collect()
    }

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
            .field("data", &self.data())
            .finish()
    }
}

struct Data<'a>(&'a [u8]);

impl<'a> Data<'a> {
    fn data(&'a self) -> &'a [u8] {
        &self.0[size_of::<Guid>()..]
    }

    fn owner(&'a self) -> &'a Guid {
        unsafe { &*(self.0.as_ptr() as *const Guid) }
    }
}

impl Debug for Data<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Data")
            .field("owner", self.owner())
            .field("data", &self.data())
            .finish()
    }
}
