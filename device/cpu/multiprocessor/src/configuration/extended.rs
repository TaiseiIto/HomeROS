//! # References
//! * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.4 Extended MP Configuration Table Entries

mod bus_hierarchy_descriptor;
mod compatibility_bus_address_space_modifier;
mod system_address_space_mapping;

use core::{
    fmt::{Debug, Formatter, Result},
    mem::size_of,
};

#[derive(Debug)]
pub enum EntryRef<'a> {
    SystemAddressSpaceMapping(&'a system_address_space_mapping::Entry),
    BusHierarchyDescriptor(&'a bus_hierarchy_descriptor::Entry),
    CompatibilityBusAddressSpaceModifier(&'a compatibility_bus_address_space_modifier::Entry),
}

impl<'a> From<&'a Header> for EntryRef<'a> {
    fn from(header: &'a Header) -> Self {
        let pointer: *const Header = header as *const Header;
        match header.get_type() {
            Type::SystemAddressSpaceMapping => Self::SystemAddressSpaceMapping(unsafe {
                &*(pointer as *const system_address_space_mapping::Entry)
            }),
            Type::BusHierarchyDescriptor => Self::BusHierarchyDescriptor(unsafe {
                &*(pointer as *const bus_hierarchy_descriptor::Entry)
            }),
            Type::CompatibilityBusAddressSpaceModifier => {
                Self::CompatibilityBusAddressSpaceModifier(unsafe {
                    &*(pointer as *const compatibility_bus_address_space_modifier::Entry)
                })
            }
        }
    }
}

pub struct Table<'a>(&'a [u8]);

impl<'a> From<&'a [u8]> for Table<'a> {
    fn from(table: &'a [u8]) -> Self {
        Self(table)
    }
}

impl<'a> Iterator for Table<'a> {
    type Item = EntryRef<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let Self(bytes) = self;
        let (header, remaining_bytes): (&Header, &[u8]) = Header::read(bytes)?;
        *bytes = remaining_bytes;
        Some(header.into())
    }
}

#[derive(packed::Accessor)]
#[repr(C, packed)]
struct Header {
    typ: u8,
    length: u8,
}

impl Header {
    fn get_length(&self) -> usize {
        self.length() as usize
    }

    fn get_type(&self) -> Type {
        self.typ().into()
    }

    fn read(bytes: &[u8]) -> Option<(&Self, &[u8])> {
        let header: &Self = unsafe { &*(bytes.get(0..size_of::<Self>())?.as_ptr() as *const Self) };
        let (_, remaining_bytes): (&[u8], &[u8]) = bytes.split_at_checked(header.get_length())?;
        Some((header, remaining_bytes))
    }
}

impl Debug for Header {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Header")
            .field("typ", &self.get_type())
            .field("length", &self.get_length())
            .finish()
    }
}

/// # TODO
/// * Add unknown type
#[derive(Debug, Eq, PartialEq)]
enum Type {
    SystemAddressSpaceMapping,
    BusHierarchyDescriptor,
    CompatibilityBusAddressSpaceModifier,
}

impl From<u8> for Type {
    fn from(typ: u8) -> Self {
        match typ {
            128 => Self::SystemAddressSpaceMapping,
            129 => Self::BusHierarchyDescriptor,
            130 => Self::CompatibilityBusAddressSpaceModifier,
            _ => panic!("Unknown type {:#x?}", typ),
        }
    }
}
