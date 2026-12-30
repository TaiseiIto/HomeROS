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
    information: PhantomData<Info>,
}

impl Table {
    /// # References
    /// * [EFI_IMAGE_SECURITY_DATABASE_GUID](https://uefi.org/specs/UEFI/2.11/32_Secure_Boot_and_Driver_Signing.html#uefi-image-variable-guid-variable-name)
    pub const GUID: Guid = guid!("d719b2cb-3d3a-4596-a3bc-dad00e67656f");
}

impl Debug for Table {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Table")
            .field("number_of_images", &self.number_of_images)
            .finish()
    }
}

impl configuration::Table for Table {}
