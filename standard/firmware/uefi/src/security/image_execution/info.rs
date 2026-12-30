use {
    super::Info,
    crate::{Guid, configuration, guid},
    core::{
        fmt::{Debug, Formatter, Result},
        marker::PhantomData,
    },
};

/// # References
/// * [EFI_IMAGE_EXECUTION_INFO_TABLE](https://uefi.org/specs/UEFI/2.11/32_Secure_Boot_and_Driver_Signing.html#image-execution-information-table)
#[repr(C)]
pub struct Table {
    number_of_images: usize,
    info: PhantomData<Info>,
}

impl Table {
    /// # References
    /// * [EFI_IMAGE_SECURITY_DATABASE_GUID](https://uefi.org/specs/UEFI/2.11/32_Secure_Boot_and_Driver_Signing.html#uefi-image-variable-guid-variable-name)
    pub const GUID: Guid = guid!("d719b2cb-3d3a-4596-a3bc-dad00e67656f");

    fn iter(&self) -> Infos<'_> {
        let Self {
            number_of_images,
            info,
        } = self;
        Infos {
            length: *number_of_images,
            info: unsafe { &*(info as *const PhantomData<Info> as *const Info) },
        }
    }
}

impl Debug for Table {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter.debug_list().entries(self.iter()).finish()
    }
}

impl configuration::Table for Table {}

struct Infos<'a> {
    length: usize,
    info: &'a Info,
}

impl<'a> Iterator for Infos<'a> {
    type Item = &'a Info;

    fn next(&mut self) -> Option<Self::Item> {
        let Self { length, info } = self;
        *length = length.checked_sub(1)?;
        let output: Self::Item = *info;
        *info = unsafe { &*((output as *const Info).byte_add(output.size())) };
        Some(output)
    }
}
