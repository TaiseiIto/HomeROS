use crate::{Guid, configuration::Table, guid};

/// # References
/// * [EFI_IMAGE_EXECUTION_INFO](https://uefi.org/specs/UEFI/2.11/32_Secure_Boot_and_Driver_Signing.html#image-execution-information-table)
/// # TODO
/// * Add all fields.
#[derive(Debug)]
#[repr(C)]
pub struct ImageExecutionInfo {}

impl ImageExecutionInfo {
    /// # References
    /// * [EFI_IMAGE_SECURITY_DATABASE_GUID](https://uefi.org/specs/UEFI/2.11/32_Secure_Boot_and_Driver_Signing.html#uefi-image-variable-guid-variable-name)
    pub const GUID: Guid = guid!("d719b2cb-3d3a-4596-a3bc-dad00e67656f");
}

impl Table for ImageExecutionInfo {}
