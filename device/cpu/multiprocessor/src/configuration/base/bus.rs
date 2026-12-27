use {
    super::Type,
    core::fmt::{Debug, Formatter, Result},
};

/// # References
/// * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.3.2 Bus Entryes
#[derive(packed::Accessor)]
#[repr(C, packed)]
struct Entry {
    entry_type: Type,
    bus_id: u8,
    bus_type_string: [u8; 6],
}

impl Entry {
    fn get_bus_type_string(&self) -> &str {
        str::from_utf8(&self.bus_type_string[..]).unwrap()
    }
}

impl Debug for Entry {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Entry")
            .field("entry_type", &self.entry_type())
            .field("bus_id", &self.bus_id())
            .field("bus_type_string", &self.get_bus_type_string())
            .finish()
    }
}
