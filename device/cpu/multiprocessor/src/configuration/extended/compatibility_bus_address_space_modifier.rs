use super::Header;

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

#[io::register]
struct AddressMod {
    pr: bool,
    __: [bool; 7],
}
