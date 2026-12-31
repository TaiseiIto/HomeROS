use {
    alloc::vec::Vec,
    core::{
        fmt::{Debug, Formatter, Result},
        marker::PhantomData,
        mem::{offset_of, size_of},
    },
};

/// # References
/// * [MCFG table](https://wiki.osdev.org/PCI_Express)
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Table {
    header: super::Header,
    reserved: u64,
    allocations: PhantomData<Allocation>,
}

impl Table {
    fn get_allocations(&self) -> Vec<&Allocation> {
        self.header.bytes()[offset_of!(Self, allocations)..]
            .chunks(size_of::<Allocation>())
            .map(|allocation| unsafe { &*(allocation.as_ptr() as *const Allocation) })
            .collect()
    }
}

impl Debug for Table {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Table")
            .field("header", &self.header())
            .field("allocations", &self.get_allocations())
            .finish()
    }
}

impl super::Table for Table {
    fn initialize(&self) {}
}

#[derive(packed::Accessor)]
#[repr(C, packed)]
struct Allocation {
    base_address: u64,
    pci_segment_group_number: u16,
    start_pci_bus_number: u8,
    end_pci_bus_number: u8,
    reserved: u32,
}

impl Debug for Allocation {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Allocation")
            .field("base_address", &self.base_address())
            .field("pci_segment_group_number", &self.pci_segment_group_number())
            .field("start_pci_bus_number", &self.start_pci_bus_number())
            .field("end_pci_bus_number", &self.end_pci_bus_number())
            .finish()
    }
}
