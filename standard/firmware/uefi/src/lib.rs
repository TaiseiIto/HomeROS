#![no_std]
#![feature(ascii_char)]

extern crate alloc;

mod configuration;
mod pi;
mod protocol;
pub mod security;
pub mod service;
pub mod system;
mod table;

use {
    alloc::{
        string::{String, ToString},
        vec::Vec,
    },
    core::{
        fmt::{Debug, Display, Formatter, Result},
        mem::size_of,
        ptr::read,
    },
    uuid_from_str::uuid as guid,
};

/// # References
/// * [EFI_GUID](https://uefi.org/specs/UEFI/2.11/07_Services_Boot_Services.html#efi-boot-services-installprotocolinterface)
type Guid = uuid::Uuid;

/// # References
/// * [EFI_STATUS](https://uefi.org/specs/UEFI/2.11/02_Overview.html#data-types)
#[derive(Debug, Eq, PartialEq)]
#[must_use]
#[repr(transparent)]
pub struct Status(usize);

impl Status {
    /// # References
    /// * [Status Codes](https://uefi.org/specs/UEFI/2.11/Apx_D_Status_Codes.html)
    const SUCCESS: Self = Self(0);
    const BUFFER_TOO_SMALL: Self = Self((1 << (usize::BITS - 1)) + 5);

    pub fn assert(self) {
        assert_eq!(self, Self::SUCCESS);
    }

    pub fn assert_buffer_too_small(self) {
        assert_eq!(self, Self::BUFFER_TOO_SMALL);
    }
}

/// # References
/// * [CHAR16](https://uefi.org/specs/UEFI/2.11/02_Overview.html#data-types)
pub type Char16 = u16;

#[derive(Clone)]
#[repr(transparent)]
pub struct String16(*const Char16);

impl String16 {
    pub fn size(&self) -> usize {
        self.length() * size_of::<Char16>()
    }

    fn chars(&self) -> Vec<Char16> {
        self.clone().collect()
    }

    fn length(&self) -> usize {
        self.chars().len()
    }
}

impl Debug for String16 {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        write!(formatter, "{:#x?}", self.to_string())
    }
}

impl Display for String16 {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter.write_str(String::from_utf16(&self.chars()[..]).unwrap().as_str())
    }
}

impl From<*const Char16> for String16 {
    fn from(pointer: *const Char16) -> Self {
        Self(pointer)
    }
}

impl Iterator for String16 {
    type Item = Char16;

    fn next(&mut self) -> Option<Self::Item> {
        let Self(pointer) = self;
        match unsafe { read(*pointer) } {
            0 => None,
            char16 => {
                *pointer = unsafe { pointer.add(1) };
                Some(char16)
            }
        }
    }
}

/// # References
/// * [EFI_EVENT](https://uefi.org/specs/UEFI/2.11/02_Overview.html#data-types)
/// * [EFI_EVENT](https://uefi.org/specs/UEFI/2.11/07_Services_Boot_Services.html#efi-boot-services-createevent)
pub type Event = *const Void;

/// # References
/// * [EFI_HANDLE](https://uefi.org/specs/UEFI/2.11/02_Overview.html#data-types)
/// * [EFI_HANDLE](https://uefi.org/specs/UEFI/2.11/07_Services_Boot_Services.html#efi-boot-services-installprotocolinterface)
pub type Handle = *const Void;

/// # References
/// * [EFI_HANDLE](https://uefi.org/specs/UEFI/2.11/02_Overview.html#data-types)
/// * [EFI_HANDLE](https://uefi.org/specs/UEFI/2.11/07_Services_Boot_Services.html#efi-boot-services-installprotocolinterface)
pub type HandleMut = *mut Void;

/// # References
/// * [VOID](https://uefi.org/specs/UEFI/2.11/02_Overview.html#data-types)
pub type Void = ();
