use {
    super::Header,
    super::generic_port::{Flags, FlagsRaw},
    core::fmt::{Debug, Formatter, Result},
};

/// # References
/// * [Generic Initiator Affinity Structure](https://uefi.org/specs/ACPI/6.6/05_ACPI_Software_Programming_Model.html#generic-initiator-affinity-structure)
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Affinity {
    header: Header,
    reserved0: u8,
    device_handle_type: u8,
    proximity_domain: u32,
    device_handle: u128,
    flags: FlagsRaw,
    reserved1: u32,
}

impl Affinity {
    fn get_device_handle(&self) -> DeviceHandle {
        match self.get_device_handle_type() {
            Type::Acpi => DeviceHandle::Acpi(self.device_handle().into()),
            Type::Pci => DeviceHandle::Pci(self.device_handle().into()),
        }
    }

    fn get_device_handle_type(&self) -> Type {
        self.device_handle_type().into()
    }

    fn get_flags(&self) -> Flags {
        self.flags().into()
    }
}

impl Debug for Affinity {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Affinity")
            .field("header", &self.header())
            .field("proximity_domain", &self.proximity_domain())
            .field("device_handle", &self.get_device_handle())
            .field("flags", &self.get_flags())
            .finish()
    }
}

#[derive(Debug)]
pub enum DeviceHandle {
    Acpi(Acpi),
    Pci(Pci),
}

#[derive(Clone, packed::Accessor)]
#[repr(C, packed)]
pub struct Acpi {
    hid: u64,
    uid: u32,
    reserved: u32,
}

impl Debug for Acpi {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Acpi")
            .field("hid", &self.hid())
            .field("uid", &self.uid())
            .finish()
    }
}

impl From<u128> for Acpi {
    fn from(acpi: u128) -> Self {
        unsafe { &*(&acpi as *const u128 as *const Self) }.clone()
    }
}

#[derive(Clone, packed::Accessor)]
#[repr(C, packed)]
pub struct Pci {
    segment: u16,
    bdf_number: u16,
    reserved: [u8; 12],
}

impl Debug for Pci {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Pci")
            .field("segment", &self.segment())
            .field("bdf_number", &self.bdf_number())
            .finish()
    }
}

impl From<u128> for Pci {
    fn from(pci: u128) -> Self {
        unsafe { &*(&pci as *const u128 as *const Self) }.clone()
    }
}

#[derive(Debug)]
pub enum Type {
    Acpi,
    Pci,
}

impl From<u8> for Type {
    fn from(typ: u8) -> Self {
        match typ {
            0 => Self::Acpi,
            1 => Self::Pci,
            _ => panic!("Unknown Type {:#x?}", typ),
        }
    }
}
