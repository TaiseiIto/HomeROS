use {
    super::{
        Header,
        generic_initiator::{DeviceHandle, Type},
    },
    core::fmt::{Debug, Formatter, Result},
};

/// # References
/// * [Generic Port Affinity Structure](https://uefi.org/specs/ACPI/6.6/05_ACPI_Software_Programming_Model.html#generic-port-affinity-structure)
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

#[io::register]
pub struct Flags {
    enabled: bool,
    architectural_transactions: bool,
    __: [bool; 30],
}
