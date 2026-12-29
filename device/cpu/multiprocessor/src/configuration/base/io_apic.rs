use {
    super::Type,
    core::fmt::{Debug, Formatter, Result},
    interrupt::apic,
};

/// # References
/// * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.3.3 I/O APIC Entries
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Entry {
    entry: u8,
    id: u8,
    version: u8,
    flags: FlagsRaw,
    memory_mapped_address: u32,
}

impl Entry {
    pub fn initialize(&self) {
        interrupt::apic::io::initialize(self.memory_mapped_address() as usize);
    }

    fn get_flags(&self) -> Flags {
        self.flags().into()
    }
}

impl Debug for Entry {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Entry")
            .field("entry", &self.entry())
            .field("id", &self.id())
            .field("version", &self.version())
            .field("flags", &self.get_flags())
            .field("memory_mapped_address", &self.memory_mapped_address())
            .field("indirect", &interrupt::apic::io::indirect::Registers::get())
            .finish()
    }
}

impl super::Entry for Entry {
    const TYPE: Type = Type::IoApic;

    fn get_type(&self) -> u8 {
        self.entry()
    }
}

#[io::register]
struct Flags {
    en: bool,
    __: [bool; 7],
}
