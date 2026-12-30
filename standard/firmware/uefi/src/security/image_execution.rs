pub mod info;

use {
    super::signature::List,
    crate::{Char16, String16, protocol::device_path::Protocol},
    core::{
        fmt::{Debug, Formatter, Result},
        marker::PhantomData,
        mem::size_of,
    },
};

/// # References
/// * [EFI_IMAGE_EXECUTION_INFO](https://uefi.org/specs/UEFI/2.11/32_Secure_Boot_and_Driver_Signing.html#image-execution-information-table)
#[repr(C)]
struct Info {
    action: u32,
    info_size: u32,
    name: PhantomData<Char16>,
}

impl Info {
    fn action(&self) -> Action {
        self.action.into()
    }

    fn device_path(&self) -> &Protocol {
        unsafe {
            &*((&self.name as *const PhantomData<Char16>).byte_add(self.name().size())
                as *const Protocol)
        }
    }

    fn name(&self) -> String16 {
        (&self.name as *const PhantomData<Char16> as *const Char16).into()
    }

    fn signature(&self) -> &List {
        unsafe {
            &*(&self.name as *const PhantomData<Char16> as *const List)
                .byte_add(self.name().size() + self.device_path().size())
        }
    }

    fn size(&self) -> usize {
        self.info_size as usize
    }
}

impl Debug for Info {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Info")
            .field("action", &self.action())
            .field("info_size", &self.info_size)
            .field("name", &self.name())
            .field("device_path", self.device_path())
            .field("signature", self.signature())
            .finish()
    }
}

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
