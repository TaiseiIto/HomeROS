mod bus;
mod io_apic;
mod io_interrupt_assignment;
mod local_interrupt_assignment;
mod processor;

#[derive(Debug)]
#[repr(u8)]
enum Type {
    Processor = 0,
    Bus = 1,
    IoApic = 2,
    IoInterruptAssignment = 3,
    LocalInterruptAssignment = 4,
}

#[derive(Debug)]
enum InterruptType {
    Int,
    Nmi,
    Smi,
    ExtInt,
    Unknown(u8),
}

impl From<u8> for InterruptType {
    fn from(interrupt_type: u8) -> Self {
        match interrupt_type {
            0 => Self::Int,
            1 => Self::Nmi,
            2 => Self::Smi,
            3 => Self::ExtInt,
            _ => Self::Unknown(interrupt_type),
        }
    }
}

trait Table {
    const TYPE: Type;

    fn get_type(&self) -> Type;
}
