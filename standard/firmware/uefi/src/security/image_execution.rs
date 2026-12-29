use {
    crate::{Char16, Guid, String16, configuration::Table, guid},
    core::{
        fmt::{Debug, Formatter, Result},
        marker::PhantomData,
    },
};

/// # References
/// * [EFI_IMAGE_EXECUTION_INFO](https://uefi.org/specs/UEFI/2.11/32_Secure_Boot_and_Driver_Signing.html#image-execution-information-table)
/// # TODO
/// * Add all fields.
#[repr(C)]
pub struct Info {
    action: u32,
    info_size: u32,
    name: PhantomData<Char16>,
}

impl Info {
    /// # References
    /// * [EFI_IMAGE_SECURITY_DATABASE_GUID](https://uefi.org/specs/UEFI/2.11/32_Secure_Boot_and_Driver_Signing.html#uefi-image-variable-guid-variable-name)
    pub const GUID: Guid = guid!("d719b2cb-3d3a-4596-a3bc-dad00e67656f");

    fn action(&self) -> Action {
        self.action.into()
    }

    fn name(&self) -> String16 {
        (&self.name as *const PhantomData<Char16> as *const Char16).into()
    }
}

impl Debug for Info {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Info")
            .field("action", &self.action())
            .field("info_size", &self.info_size)
            .field("name", &self.name())
            .finish()
    }
}

impl Table for Info {}

/// # References
/// * [EFI_IMAGE_EXECUTION_ACTION](https://uefi.org/specs/UEFI/2.11/32_Secure_Boot_and_Driver_Signing.html#image-execution-information-table)
#[derive(Debug)]
enum Action {
    Authentication,
    AuthUntested,
    AuthSigFailed,
    AuthSigPassed,
    AuthSigNotFound,
    AuthSigFound,
    PolicyFailed,
    Initialized,
}

impl From<u32> for Action {
    fn from(action: u32) -> Self {
        match action {
            0x00000007 => Self::Authentication,
            0x00000000 => Self::AuthUntested,
            0x00000001 => Self::AuthSigFailed,
            0x00000002 => Self::AuthSigPassed,
            0x00000003 => Self::AuthSigNotFound,
            0x00000004 => Self::AuthSigFound,
            0x00000005 => Self::PolicyFailed,
            0x00000008 => Self::Initialized,
            _ => panic!("Unknown action {:#x?}", action),
        }
    }
}
