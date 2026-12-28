use {
    super::{InterruptType, Type},
    core::fmt::{Debug, Formatter, Result},
};

/// # References
/// * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.3.5 Local Interrupt Assignment Entries
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Entry {
    entry: Type,
    interrupt_type: u8,
    flags: FlagsRaw,
    source_bus_id: u8,
    source_bus_irq: u8,
    destination_local_apic_id: u8,
    destination_local_apic_intin: u8,
}

impl Entry {
    fn get_flags(&self) -> Flags {
        self.flags().into()
    }

    fn get_interrupt_type(&self) -> InterruptType {
        self.interrupt_type().into()
    }
}

impl Debug for Entry {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Entry")
            .field("entry", &self.entry())
            .field("interrupt_type", &self.get_interrupt_type())
            .field("flags", &self.get_flags())
            .field("source_bus_id", &self.source_bus_id())
            .field("source_bus_irq", &self.source_bus_irq())
            .field(
                "destination_local_apic_id",
                &self.destination_local_apic_id(),
            )
            .field(
                "destination_local_apic_intin",
                &self.destination_local_apic_intin(),
            )
            .finish()
    }
}

impl super::Entry for Entry {
    const TYPE: Type = Type::LocalInterruptAssignment;

    fn get_type(&self) -> Type {
        self.entry()
    }
}

/// # References
/// * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.3.5 Local Interrupt Assignment Entries, Talbe 4-12. Local Interrupt Entry Fields
#[io::register]
struct Flags {
    po: [bool; 2],
    el: [bool; 2],
    __: [bool; 12],
}
