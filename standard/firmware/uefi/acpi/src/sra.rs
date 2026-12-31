mod generic_initiator;
mod generic_port;
mod gic_its;
mod gicc;
mod memory;
mod processor_local;
mod rintc;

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
    affinities: PhantomData<u8>,
}

impl Table {
    fn get_affinities(&self) -> Affinities<'_> {
        self.header.bytes()[offset_of!(Self, affinities)..].into()
    }
}

impl Debug for Table {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Table")
            .field("header", &self.header)
            .field("affinities", &self.get_affinities())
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

#[derive(Clone)]
struct Affinities<'a>(&'a [u8]);

impl Debug for Affinities<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter.debug_list().entries(self.clone()).finish()
    }
}

impl<'a> From<&'a [u8]> for Affinities<'a> {
    fn from(affinities: &'a [u8]) -> Self {
        Self(affinities)
    }
}

impl<'a> Iterator for Affinities<'a> {
    type Item = Affinity<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let Self(affinities) = self;
        let (header, _): (&[u8], &[u8]) = affinities.split_at_checked(size_of::<Header>())?;
        let header: &Header = unsafe { &*(header.as_ptr() as *const Header) };
        let (affinity, remaining_affinities): (&[u8], &[u8]) =
            affinities.split_at(header.get_length());
        *affinities = remaining_affinities;
        Some(match header.get_type() {
            Type::ProcessorLocalApicSapic => Self::Item::ProcessorLocalApicSapic(unsafe {
                &*(header as *const Header as *const processor_local::apic_sapic::Affinity)
            }),
            Type::Memory => Self::Item::Memory(unsafe {
                &*(header as *const Header as *const memory::Affinity)
            }),
            Type::ProcessorLocalX2Apic => Self::Item::ProcessorLocalX2Apic(unsafe {
                &*(header as *const Header as *const processor_local::x2apic::Affinity)
            }),
            Type::Gicc => {
                Self::Item::Gicc(unsafe { &*(header as *const Header as *const gicc::Affinity) })
            }
            Type::GicIts => Self::Item::GicIts(unsafe {
                &*(header as *const Header as *const gic_its::Affinity)
            }),
            Type::GenericInitiator => Self::Item::GenericInitiator(unsafe {
                &*(header as *const Header as *const generic_initiator::Affinity)
            }),
            Type::GenericPort => Self::Item::GenericPort(unsafe {
                &*(header as *const Header as *const generic_port::Affinity)
            }),
            Type::Rintc => {
                Self::Item::Rintc(unsafe { &*(header as *const Header as *const rintc::Affinity) })
            }
        })
    }
}

#[derive(Debug)]
enum Affinity<'a> {
    ProcessorLocalApicSapic(&'a processor_local::apic_sapic::Affinity),
    Memory(&'a memory::Affinity),
    ProcessorLocalX2Apic(&'a processor_local::x2apic::Affinity),
    Gicc(&'a gicc::Affinity),
    GicIts(&'a gic_its::Affinity),
    GenericInitiator(&'a generic_initiator::Affinity),
    GenericPort(&'a generic_port::Affinity),
    Rintc(&'a rintc::Affinity),
}
