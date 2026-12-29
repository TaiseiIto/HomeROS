//! # References
//! * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.4 Extended MP Configuration Table Entries

mod bus_hierarchy_descriptor;
mod compatibility_bus_address_space_modifier;
mod system_address_space_mapping;

#[derive(packed::Accessor)]
#[repr(C, packed)]
struct Header {
    typ: Type,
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
#[repr(u8)]
enum Type {
    SystemAddressSpaceMapping = 128,
    BusHierarChyDescriptor = 129,
    CompatibilityBusAddressSpaceModifier = 130,
}
