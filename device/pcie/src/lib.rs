//! # References
//! * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf)

#![no_std]

extern crate alloc;

mod header;

use {
    alloc::collections::btree_map::BTreeMap,
    core::{
        fmt::{Debug, DebugStruct, Formatter, Result},
        ops::Range,
    },
    header::Common as Header,
};

pub struct EcamWithBusRange<'a> {
    ecam: &'a Ecam,
    bus: Range<usize>,
}

impl<'a> EcamWithBusRange<'a> {
    fn new(ecam: &'a Ecam, bus: Range<usize>) -> Self {
        Self { ecam, bus }
    }
}

impl Debug for EcamWithBusRange<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        let buses: BTreeMap<usize, BTreeMap<usize, BTreeMap<usize, &Header>>> = self.into();
        buses.fmt(formatter)
    }
}

impl<'a> From<&'a EcamWithBusRange<'a>>
    for BTreeMap<usize, BTreeMap<usize, BTreeMap<usize, &'a Header>>>
{
    fn from(
        EcamWithBusRange {
            ecam: Ecam(buses),
            bus,
        }: &'a EcamWithBusRange<'a>,
    ) -> Self {
        bus.clone()
            .filter_map(|index| {
                let bus: BTreeMap<usize, BTreeMap<usize, &Header>> = (&buses[index]).into();
                (!bus.is_empty()).then_some((index, bus))
            })
            .collect()
    }
}

#[repr(transparent)]
struct Ecam([Bus; 0x100]);

#[repr(transparent)]
struct Bus([Device; 0x20]);

impl Debug for Bus {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        let devices: BTreeMap<usize, BTreeMap<usize, &Header>> = self.into();
        devices.fmt(formatter)
    }
}

impl<'a> From<&'a Bus> for BTreeMap<usize, BTreeMap<usize, &'a Header>> {
    fn from(Bus(devices): &'a Bus) -> Self {
        devices
            .as_slice()
            .iter()
            .enumerate()
            .filter_map(|(index, device)| {
                let device: BTreeMap<usize, &Header> = device.into();
                (!device.is_empty()).then_some((index, device))
            })
            .collect()
    }
}

#[repr(transparent)]
struct Device([Function; 0x8]);

impl Debug for Device {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        let headers: BTreeMap<usize, &Header> = self.into();
        headers.fmt(formatter)
    }
}

impl<'a> From<&'a Device> for BTreeMap<usize, &'a Header> {
    fn from(Device(functions): &'a Device) -> Self {
        functions
            .as_slice()
            .iter()
            .enumerate()
            .filter_map(|(index, function)| function.header().map(|header| (index, header)))
            .collect()
    }
}

#[repr(transparent)]
struct Function([u8; 0x1000]);

impl Function {
    fn header(&self) -> Option<&Header> {
        self.try_into().ok()
    }
}

impl Debug for Function {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        let mut debug_struct: DebugStruct = formatter.debug_struct("Function");
        if let Some(header) = self.header() {
            debug_struct.field("header", header);
        }
        debug_struct.finish()
    }
}
