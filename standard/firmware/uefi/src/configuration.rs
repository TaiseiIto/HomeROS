mod debug_image;
mod lzma;
mod memory;

use {
    crate::{
        Guid, Void, guid,
        pi::{dxe, hob},
        security,
    },
    core::fmt::{self, Debug, Formatter},
};

/// # References
/// * [EFI_CONFIGURATION_TABLE](https://uefi.org/specs/UEFI/2.11/04_EFI_System_Table.html#efi-configuration-table)
/// # TODO
/// * Search all GUID appearing on the configuration tables.
#[repr(C)]
pub struct Pointer {
    guid: Guid,
    table: *mut Void,
}

impl Pointer {
    /// * [](https://github.com/mazzoo/efiguid/blob/4cba1a4a2ba3c7ed184bda308ffd1792cc2e9134/efi_guid_list.h#L577)
    const MPS_TABLE: Guid = guid!("eb9d2d2f-2d88-11d3-9a16-0090273fc14d");

    /// # References
    /// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 5.2.1 SMBIOS 2.1 (32-bit) Entry Point
    const SMBIOS32: Guid = guid!("eb9d2d31-2d88-11d3-9a16-0090273fc14d");

    /// # References
    /// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 5.2.2 SMBIOS 3.0 (64-bit) Entry Point
    const SMBIOS64: Guid = guid!("f2fd1544-9794-4a2c-992e-e5bbcf20e394");

    pub fn initialize(&self) {
        match self.guid {
            acpi::rsd::Pointer::VERSION1 | acpi::rsd::Pointer::VERSION2 => {
                unsafe { &*(self.table as *const acpi::rsd::Pointer) }.initialize()
            }
            Self::MPS_TABLE => {
                unsafe { &*(self.table as *const multiprocessor::floating_pointer::Structure) }
                    .initialize()
            }
            _ => {}
        }
    }

    pub fn table(&self) -> &dyn Table {
        match self.guid {
            acpi::rsd::Pointer::VERSION1 | acpi::rsd::Pointer::VERSION2 => unsafe {
                &*(self.table as *const acpi::rsd::Pointer)
            },
            debug_image::Table::GUID => unsafe { &*(self.table as *const debug_image::Table) },
            dxe::Table::GUID => unsafe { &*(self.table as *const dxe::Table) },
            hob::List::GUID => unsafe { &*(self.table as *const hob::List) },
            lzma::Table::GUID => unsafe { &*(self.table as *const lzma::Table) },
            memory::attributes::Table::GUID => unsafe {
                &*(self.table as *const memory::attributes::Table)
            },
            memory::status_code::Record::GUID => unsafe {
                &*(self.table as *const memory::status_code::Record)
            },
            memory::typ::Table::GUID => unsafe { &*(self.table as *const memory::typ::Table) },
            security::image_execution::info::Table::GUID => unsafe {
                &*(self.table as *const security::image_execution::info::Table)
            },
            Self::MPS_TABLE => unsafe {
                &*(self.table as *const multiprocessor::floating_pointer::Structure)
            },
            Self::SMBIOS32 => unsafe { &*(self.table as *const smbios::EntryPoint32) },
            Self::SMBIOS64 => unsafe { &*(self.table as *const smbios::EntryPoint64) },
            guid => panic!("Unknown GUID {:#x?}", guid),
        }
    }
}

impl Debug for Pointer {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_fmt(format_args!("{:#x?}", self.table()))
    }
}

pub trait Table: Debug {}

impl Table for acpi::rsd::Pointer {}
impl Table for multiprocessor::floating_pointer::Structure {}
impl Table for smbios::EntryPoint32 {}
impl Table for smbios::EntryPoint64 {}
