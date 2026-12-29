use super::Header;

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

#[derive(Debug)]
enum Type {
    Io,
    Memory,
    Prefetch,
    Reserved(u8),
}
