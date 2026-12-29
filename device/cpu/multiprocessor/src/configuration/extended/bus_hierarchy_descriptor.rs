use {
    super::Header,
    core::fmt::{Debug, Formatter, Result},
};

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

impl Entry {
    fn get_bus_info(&self) -> BusInfo {
        self.bus_info().into()
    }
}

impl Debug for Entry {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Entry")
            .field("header", &self.header())
            .field("bus_id", &self.bus_id())
            .field("bus_info", &self.get_bus_info())
            .field("parent_bus", &self.parent_bus())
            .field("reserved", &self.reserved())
            .finish()
    }
}

#[io::register]
struct BusInfo {
    sd: bool,
    __: [bool; 7],
}
