use super::Header;

/// # References
/// * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.4.2 Bus Hierarchy Descriptor Entry
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Entry {
    header: Header,
    bus_id: u8,
    bus_info: BusInfoRaw,
    parent_bus: u8,
    reserved: [u8; 3],
}

#[io::register]
struct BusInfo {
    sd: bool,
    __: [bool; 7],
}
