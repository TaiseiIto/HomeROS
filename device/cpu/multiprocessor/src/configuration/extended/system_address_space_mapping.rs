use {
    super::Header,
    core::fmt::{Debug, Formatter, Result},
};

/// # References
/// * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.4.1 System Address Space Mapping Entries
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Entry {
    header: Header,
    bus_id: u8,
    typ: u8,
    base: u64,
    length: u64,
}

impl Entry {
    fn get_type(&self) -> Type {
        self.typ().into()
    }
}

impl Debug for Entry {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Entry")
            .field("header", &self.header())
            .field("bus_id", &self.bus_id())
            .field("typ", &self.get_type())
            .field("base", &self.base())
            .field("length", &self.length())
            .finish()
    }
}

#[derive(Debug)]
enum Type {
    Io,
    Memory,
    Prefetch,
}

impl From<u8> for Type {
    fn from(typ: u8) -> Self {
        match typ {
            0 => Self::Io,
            1 => Self::Memory,
            2 => Self::Prefetch,
            _ => panic!("Unknown type {:#x?}", typ),
        }
    }
}
