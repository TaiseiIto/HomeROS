use {super::Type, interrupt::apic};

/// # References
/// * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.3.3 I/O APIC Entries
#[derive(packed::Accessor)]
#[repr(C, packed)]
struct Entry {
    entry_type: Type,
    id: u8,
    version: u8,
    flags: Flags,
    // # TODO
    // * print IO APIC.
    memory_mapped_address: u32,
}

#[io::register]
struct Flags {
    en: bool,
    __: [bool; 7],
}
