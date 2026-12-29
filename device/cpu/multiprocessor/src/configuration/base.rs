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

impl EntryRef<'_> {
    pub fn initialize(&self) {
        if let Self::IoApic(entry) = self {
            entry.initialize();
        }
    }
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

    fn get_type(&self) -> u8;

    fn read(bytes: &[u8]) -> Option<(&Self, &[u8])> {
        let (table, remaining_bytes): (&[u8], &[u8]) = bytes.split_at_checked(size_of::<Self>())?;
        let table: &Self = unsafe { &*(table.as_ptr() as *const Self) };
        (Self::TYPE == table.get_type().into()).then_some((table, remaining_bytes))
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

#[derive(Debug, Eq, PartialEq)]
enum Type {
    Processor,
    Bus,
    IoApic,
    IoInterruptAssignment,
    LocalInterruptAssignment,
}

impl From<u8> for Type {
    fn from(typ: u8) -> Self {
        match typ {
            0 => Self::Processor,
            1 => Self::Bus,
            2 => Self::IoApic,
            3 => Self::IoInterruptAssignment,
            4 => Self::LocalInterruptAssignment,
            _ => panic!("Unknown type {:#x?}", typ),
        }
    }
}
