//! # References
//! * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.4 Extended MP Configuration Table Entries

mod bus_hierarchy_descriptor;
mod compatibility_bus_address_space_modifier;
mod system_address_space_mapping;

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
}

/// # TODO
/// * Add unknown type
#[derive(Debug, Eq, PartialEq)]
enum Type {
    SystemAddressSpaceMapping = 128,
    BusHierarchyDescriptor = 129,
    CompatibilityBusAddressSpaceModifier = 130,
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
