mod bus;
mod io_apic;
mod io_interrupt_assignment;
mod local_interrupt_assignment;
mod processor;

use core::{fmt::Debug, mem::size_of};

#[derive(Debug, Eq, PartialEq)]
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

trait Entry: Debug + Sized {
    const TYPE: Type;

    fn get_type(&self) -> Type;

    fn read(bytes: &[u8]) -> Option<(&Self, &[u8])> {
        let (table, remaining_bytes): (&[u8], &[u8]) = bytes.split_at_checked(size_of::<Self>())?;
        let table: &Self = unsafe { &*(table.as_ptr() as *const Self) };
        (table.get_type() == Self::TYPE).then_some((table, remaining_bytes))
    }
}
