//! # References
//! * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.3 Base MP Configuration Table Entries

mod bus;
mod io_apic;
mod io_interrupt_assignment;
mod local_interrupt_assignment;
mod processor;

use core::{fmt::Debug, mem::size_of};

#[derive(Debug)]
pub enum EntryRef<'a> {
    Processor(&'a processor::Entry),
    Bus(&'a bus::Entry),
    IoApic(&'a io_apic::Entry),
    IoInterruptAssignment(&'a io_interrupt_assignment::Entry),
    LocalInterruptAssignment(&'a local_interrupt_assignment::Entry),
}

pub struct Table<'a>(&'a [u8]);

impl<'a> From<&'a [u8]> for Table<'a> {
    fn from(table: &'a [u8]) -> Self {
        Self(table)
    }
}

impl<'a> Iterator for Table<'a> {
    type Item = EntryRef<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let Self(bytes) = self;
        processor::Entry::read(bytes)
            .map(|(entry, remaining_bytes)| {
                *bytes = remaining_bytes;
                EntryRef::Processor(entry)
            })
            .or_else(|| {
                bus::Entry::read(bytes).map(|(entry, remaining_bytes)| {
                    *bytes = remaining_bytes;
                    EntryRef::Bus(entry)
                })
            })
            .or_else(|| {
                io_apic::Entry::read(bytes).map(|(entry, remaining_bytes)| {
                    *bytes = remaining_bytes;
                    EntryRef::IoApic(entry)
                })
            })
            .or_else(|| {
                io_interrupt_assignment::Entry::read(bytes).map(|(entry, remaining_bytes)| {
                    *bytes = remaining_bytes;
                    EntryRef::IoInterruptAssignment(entry)
                })
            })
            .or_else(|| {
                local_interrupt_assignment::Entry::read(bytes).map(|(entry, remaining_bytes)| {
                    *bytes = remaining_bytes;
                    EntryRef::LocalInterruptAssignment(entry)
                })
            })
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

/// # TODO
/// * Add unkown type.
#[derive(Debug, Eq, PartialEq)]
#[repr(u8)]
enum Type {
    Processor = 0,
    Bus = 1,
    IoApic = 2,
    IoInterruptAssignment = 3,
    LocalInterruptAssignment = 4,
}
