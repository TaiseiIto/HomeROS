mod processor_local;

use core::{
    fmt::{Debug, Formatter, Result},
    marker::PhantomData,
    mem::offset_of,
};

/// # References
/// * [System Resource Affinity Table (SRAT)](https://uefi.org/specs/ACPI/6.6/05_ACPI_Software_Programming_Model.html#system-resource-affinity-table-srat)
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Table {
    header: super::Header,
    reserved: [u8; 12],
    structures: PhantomData<u8>,
}

impl Table {
    fn get_structures(&self) -> &[u8] {
        &self.header.bytes()[offset_of!(Self, structures)..]
    }
}

impl Debug for Table {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Table")
            .field("header", &self.header)
            .field("structures", &self.get_structures())
            .finish()
    }
}

impl super::Table for Table {
    fn initialize(&self) {}
}

#[derive(packed::Accessor)]
#[repr(C, packed)]
struct Header {
    typ: u8,
    length: u8,
}

impl Header {
    fn get_length(&self) -> usize {
        self.length().into()
    }

    fn get_type(&self) -> Type {
        self.typ().into()
    }
}

impl Debug for Header {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Header")
            .field("type", &self.get_type())
            .field("length", &self.get_length())
            .finish()
    }
}

#[derive(Debug)]
enum Type {
    ProcessorLocalApicSapic,
    Memory,
    ProcessorLocalX2Apic,
    Gicc,
    GicIts,
    GenericInitiator,
    GenericPort,
    Rintc,
}

impl From<u8> for Type {
    fn from(typ: u8) -> Self {
        match typ {
            0 => Self::ProcessorLocalApicSapic,
            1 => Self::Memory,
            2 => Self::ProcessorLocalX2Apic,
            3 => Self::Gicc,
            4 => Self::GicIts,
            5 => Self::GenericInitiator,
            6 => Self::GenericPort,
            7 => Self::Rintc,
            _ => panic!("Unknown Type {:#x?}", typ),
        }
    }
}

trait Affinity: Debug {}
