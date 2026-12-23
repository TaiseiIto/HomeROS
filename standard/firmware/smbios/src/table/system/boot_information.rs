use {
    crate::Header,
    alloc::vec::Vec,
    core::{marker::PhantomData, mem::offset_of, slice::from_raw_parts},
};

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.33 System Boot Information (Type 32)
#[derive(packed::Accessor, table::Table)]
#[print(get_status)]
#[repr(C, packed)]
pub struct Table {
    header: Header,
    reserved: [u8; 6],
    status: PhantomData<u8>,
}

impl Table {
    fn get_status(&self) -> Vec<Status> {
        unsafe {
            from_raw_parts(
                &self.status as *const PhantomData<u8> as *const u8,
                self.header.size() - offset_of!(Self, status),
            )
        }
        .iter()
        .copied()
        .map(Into::into)
        .collect()
    }
}

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.33.1 System boot status
#[derive(Debug)]
enum Status {
    NoErrors,
    NoBootableMedia,
    NormalOperatingSystemFailedToLoad,
    FirmwareDetectedHardwareFailure,
    OperatingSystemDetectedHardwareFailure,
    UserRequestedBoot,
    SystemSecurityViolation,
    PreviouslyRequestedImage,
    SystemWatchdogTimerExpired,
    Reserved(u8),
    VendorSpecific(u8),
    ProductSpecific(u8),
}

impl From<u8> for Status {
    fn from(status: u8) -> Self {
        match status {
            0 => Self::NoErrors,
            1 => Self::NoBootableMedia,
            2 => Self::NormalOperatingSystemFailedToLoad,
            3 => Self::FirmwareDetectedHardwareFailure,
            4 => Self::OperatingSystemDetectedHardwareFailure,
            5 => Self::UserRequestedBoot,
            6 => Self::SystemSecurityViolation,
            7 => Self::PreviouslyRequestedImage,
            8 => Self::SystemWatchdogTimerExpired,
            9..=127 => Self::Reserved(status),
            128..=191 => Self::VendorSpecific(status),
            192..=255 => Self::ProductSpecific(status),
        }
    }
}
