use {
    super::Header,
    core::fmt::{Debug, Formatter, Result},
};

/// # References
/// * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.4.3 Compatibility Bus Address Space Modifier Entry
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Entry {
    header: Header,
    bus_id: u8,
    address_mod: AddressModRaw,
    predefined_range_list: u32,
}

impl Entry {
    fn get_address_mod(&self) -> AddressMod {
        self.address_mod().into()
    }
}

impl Debug for Entry {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Entry")
            .field("header", &self.header())
            .field("bus_id", &self.bus_id())
            .field("address_mod", &self.get_address_mod())
            .field("predefined_range_list", &self.predefined_range_list())
            .finish()
    }
}

#[io::register]
struct AddressMod {
    pr: bool,
    __: [bool; 7],
}
