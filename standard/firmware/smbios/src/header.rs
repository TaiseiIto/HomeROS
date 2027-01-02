use {
    crate::{
        Strings, Table,
        table::{
            baseboard_information, cache_information, memory, oem, physical_memory_array,
            platform_firmware_information, port_connector_information, processor_information,
            system,
        },
    },
    alloc::{string::String, vec::Vec},
    core::fmt::{self, Debug, Formatter},
};

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 6.1.2 Structure header format
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Header {
    typ: u8,
    length: u8,
    handle: u16,
}

impl Header {
    pub fn filter(&self) -> Option<&Self> {
        (!matches!(self.get_type(), Type::EndOfTable)).then_some(self)
    }

    pub fn get_type(&self) -> Type {
        self.typ().into()
    }

    pub fn next_header(&self) -> &Self {
        unsafe { &*(self as *const Self).byte_add(self.size() + self.strings().size()) }
    }

    pub fn strings<'a>(&'a self) -> Strings<'a> {
        unsafe { &*(self as *const Self as *const u8).byte_add(self.size()) }.into()
    }

    /// # TODO
    /// * Implement all table types.
    pub fn table(&self) -> &dyn Table {
        match self.get_type() {
            Type::PlatformFirmwareInformation => unsafe {
                &*(self as *const Self as *const platform_firmware_information::Table)
            },
            Type::SystemInformation => unsafe {
                &*(self as *const Self as *const system::information::Table)
            },
            Type::BaseboardInformation => unsafe {
                &*(self as *const Self as *const baseboard_information::Table)
            },
            Type::SystemEnclosure => unsafe {
                &*(self as *const Self as *const system::enclosure::Table)
            },
            Type::ProcessorInformation => unsafe {
                &*(self as *const Self as *const processor_information::Table)
            },
            Type::CacheInformation => unsafe {
                &*(self as *const Self as *const cache_information::Table)
            },
            Type::PortConnectorInformation => unsafe {
                &*(self as *const Self as *const port_connector_information::Table)
            },
            Type::SystemSlot => unsafe { &*(self as *const Self as *const system::slot::Table) },
            Type::OemStrings => unsafe { &*(self as *const Self as *const oem::strings::Table) },
            Type::PhysicalMemoryArray => unsafe {
                &*(self as *const Self as *const physical_memory_array::Table)
            },
            Type::MemoryDevice => unsafe {
                &*(self as *const Self as *const memory::device::Table)
            },
            Type::MemoryArrayMappedAddress => unsafe {
                &*(self as *const Self as *const memory::array_mapped_address::Table)
            },
            Type::SystemBootInformation => unsafe {
                &*(self as *const Self as *const system::boot_information::Table)
            },
            Type::OemSpecific(_) => unsafe {
                &*(self as *const Self as *const oem::specific::Table)
            },
            typ => panic!("Unknown type {:#x?}", typ),
        }
    }

    pub fn size(&self) -> usize {
        self.length() as usize
    }
}

impl Debug for Header {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let strings: Vec<String> = self.strings().collect();
        formatter
            .debug_struct("Header")
            .field("typ", &self.get_type())
            .field("length", &self.length())
            .field("handle", &self.handle())
            .field("strings", &strings)
            .finish()
    }
}

#[derive(Debug)]
pub enum Type {
    PlatformFirmwareInformation,
    SystemInformation,
    BaseboardInformation,
    SystemEnclosure,
    ProcessorInformation,
    CacheInformation,
    PortConnectorInformation,
    SystemSlot,
    OemStrings,
    PhysicalMemoryArray,
    MemoryDevice,
    MemoryArrayMappedAddress,
    SystemBootInformation,
    /// # References
    /// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.49 End-of-Table (Type 127)
    Inactive,
    EndOfTable,
    OemSpecific(u8),
}

impl From<u8> for Type {
    fn from(typ: u8) -> Self {
        match typ {
            0 => Self::PlatformFirmwareInformation,
            1 => Self::SystemInformation,
            2 => Self::BaseboardInformation,
            3 => Self::SystemEnclosure,
            4 => Self::ProcessorInformation,
            7 => Self::CacheInformation,
            8 => Self::PortConnectorInformation,
            9 => Self::SystemSlot,
            11 => Self::OemStrings,
            16 => Self::PhysicalMemoryArray,
            17 => Self::MemoryDevice,
            19 => Self::MemoryArrayMappedAddress,
            32 => Self::SystemBootInformation,
            126 => Self::Inactive,
            127 => Self::EndOfTable,
            128..=255 => Self::OemSpecific(typ),
            typ => panic!("Unknown typ {}", typ),
        }
    }
}

pub struct List<'a>(&'a Header);

impl<'a> From<&'a Header> for List<'a> {
    fn from(header: &'a Header) -> Self {
        Self(header)
    }
}

impl<'a> Iterator for List<'a> {
    type Item = &'a Header;

    fn next(&mut self) -> Option<Self::Item> {
        match self.0.filter().inspect(|_| self.0 = self.0.next_header()) {
            Some(Header { typ, .. }) if matches!((*typ).into(), Type::Inactive) => self.next(),
            next => next,
        }
    }
}
