use {
    super::Type,
    core::fmt::{Debug, Formatter, Result},
};

/// # References
/// * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.3.2 Bus Entryes
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Entry {
    entry: Type,
    id: u8,
    type_string: [u8; 6],
}

impl Entry {
    fn get_type_string(&self) -> &str {
        str::from_utf8(&self.type_string[..]).unwrap()
    }
}

impl Debug for Entry {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Entry")
            .field("entry", &self.entry())
            .field("id", &self.id())
            .field("type_string", &self.get_type_string())
            .finish()
    }
}

impl super::Entry for Entry {
    const TYPE: Type = Type::Bus;

    fn get_type(&self) -> Type {
        self.entry()
    }
}
