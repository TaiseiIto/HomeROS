mod interrupt_source_override;
mod io_apic;
mod local_apic_nmi;
mod processor_local_apic;

use {
    alloc::vec::Vec,
    core::{
        fmt::{Debug, Formatter, Result},
        marker::PhantomData,
        mem::{offset_of, size_of, take},
    },
};

/// # References
/// * [Multiple APIC Description Table (MADT)](https://uefi.org/specs/ACPI/6.6/05_ACPI_Software_Programming_Model.html#multiple-apic-description-table-madt)
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Table {
    header: super::Header,
    local_interrupt_controller_address: u32,
    flags: FlagsRaw,
    interrupt_controller_structure: PhantomData<u8>,
}

impl Table {
    fn get_flags(&self) -> Flags {
        self.flags().into()
    }

    fn get_interrupt_controller_structure_bytes(&self) -> &[u8] {
        &self.header.bytes()[offset_of!(Self, interrupt_controller_structure)..]
    }

    fn get_interrupt_controller_structure_bytes_mut(&mut self) -> &mut [u8] {
        &mut self.header.bytes_mut()[offset_of!(Self, interrupt_controller_structure)..]
    }

    fn get_structures(&self) -> Vec<&dyn Structure> {
        let headers: Headers = self.get_interrupt_controller_structure_bytes().into();
        headers.map(Header::as_structure).collect()
    }

    fn get_structures_mut(&mut self) -> Vec<&mut dyn Structure> {
        let headers: HeadersMut = self.get_interrupt_controller_structure_bytes_mut().into();
        headers.map(Header::as_structure_mut).collect()
    }

    fn local_interrupt_controller(&self) -> &interrupt::apic::local::Registers {
        unsafe {
            &*(self.local_interrupt_controller_address() as usize
                as *const interrupt::apic::local::Registers)
        }
    }
}

impl Debug for Table {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Table")
            .field("header", &self.header)
            .field(
                "local_interrupt_controller",
                self.local_interrupt_controller(),
            )
            .field("flags", &self.get_flags())
            .field("interrupt_controller_structures", &self.get_structures())
            .finish()
    }
}

impl super::Table for Table {
    fn initialize(&mut self) {
        for structure in self.get_structures_mut() {
            structure.initialize()
        }
    }
}

/// # References
/// * [Multiple APIC Flags](https://uefi.org/specs/ACPI/6.6/05_ACPI_Software_Programming_Model.html#multiple-apic-flags)
#[io::register]
struct Flags {
    pcat_compat: bool,
    __: [bool; 31],
}

#[derive(packed::Accessor)]
#[repr(C, packed)]
struct Header {
    typ: u8,
    length: u8,
}

impl Header {
    fn as_structure(&self) -> &dyn Structure {
        match self.get_type() {
            Type::ProcessorLocalApic => unsafe {
                &*(self as *const Self as *const processor_local_apic::Structure)
            },
            Type::InterruptSourceOverride => unsafe {
                &*(self as *const Self as *const interrupt_source_override::Structure)
            },
            Type::IoApic => unsafe { &*(self as *const Self as *const io_apic::Structure) },
            Type::LocalApicNmi => unsafe {
                &*(self as *const Self as *const local_apic_nmi::Structure)
            },
            typ => unimplemented!("type {:#x?}", typ),
        }
    }

    fn as_structure_mut(&mut self) -> &mut dyn Structure {
        match self.get_type() {
            Type::ProcessorLocalApic => unsafe {
                &mut *(self as *mut Self as *mut processor_local_apic::Structure)
            },
            Type::InterruptSourceOverride => unsafe {
                &mut *(self as *mut Self as *mut interrupt_source_override::Structure)
            },
            Type::IoApic => unsafe { &mut *(self as *mut Self as *mut io_apic::Structure) },
            Type::LocalApicNmi => unsafe {
                &mut *(self as *mut Self as *mut local_apic_nmi::Structure)
            },
            typ => unimplemented!("type {:#x?}", typ),
        }
    }

    fn get_type(&self) -> Type {
        self.typ().into()
    }

    fn get_length(&self) -> usize {
        self.length() as usize
    }
}

impl Debug for Header {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Header")
            .field("typ", &self.get_type())
            .field("length", &self.get_length())
            .finish()
    }
}

/// # References
/// * [Interrupt Controller Structure Types](https://uefi.org/specs/ACPI/6.6/05_ACPI_Software_Programming_Model.html#interrupt-controller-structure-types)
#[derive(Debug)]
enum Type {
    ProcessorLocalApic,
    IoApic,
    InterruptSourceOverride,
    NonMaskableInterruptSource,
    LocalApicNmi,
    LocalApicAddressOverrice,
    IoSapic,
    LocalSapic,
    PlatformInterruptSources,
    ProcessorLocalX2apic,
    LocalXapicNmi,
    GicCpuInterface,
    GicDistributor,
    GicMsiFrame,
    GicRedistributor,
    GicInterruptTranslationService,
    MultiprocessorWakeup,
    CoreProgrammableInterruptController,
    LegacyIoProgrammableInterruptController,
    HyperTransportProgrammableInterruptController,
    ExtendIoProgrammableInterruptController,
    MsiProgrammableInterruptController,
    BridgeIoProgrammableInterruptController,
    LowPinCountProgrammableInterruptController,
    RiscvHartLocalInterruptController,
    RiscvIncomingMsiController,
    RiscvAdvancedPlatformLevelInterruptController,
    RiscvPlatformLevelInterruptController,
    Reserved(u8),
}

impl From<u8> for Type {
    fn from(typ: u8) -> Self {
        match typ {
            0x00 => Self::ProcessorLocalApic,
            0x01 => Self::IoApic,
            0x02 => Self::InterruptSourceOverride,
            0x03 => Self::NonMaskableInterruptSource,
            0x04 => Self::LocalApicNmi,
            0x05 => Self::LocalApicAddressOverrice,
            0x06 => Self::IoSapic,
            0x07 => Self::LocalSapic,
            0x08 => Self::PlatformInterruptSources,
            0x09 => Self::ProcessorLocalX2apic,
            0x0a => Self::LocalXapicNmi,
            0x0b => Self::GicCpuInterface,
            0x0c => Self::GicDistributor,
            0x0d => Self::GicMsiFrame,
            0x0e => Self::GicRedistributor,
            0x0f => Self::GicInterruptTranslationService,
            0x10 => Self::MultiprocessorWakeup,
            0x11 => Self::CoreProgrammableInterruptController,
            0x12 => Self::LegacyIoProgrammableInterruptController,
            0x13 => Self::HyperTransportProgrammableInterruptController,
            0x14 => Self::ExtendIoProgrammableInterruptController,
            0x15 => Self::MsiProgrammableInterruptController,
            0x16 => Self::BridgeIoProgrammableInterruptController,
            0x17 => Self::LowPinCountProgrammableInterruptController,
            0x18 => Self::RiscvHartLocalInterruptController,
            0x19 => Self::RiscvIncomingMsiController,
            0x1a => Self::RiscvAdvancedPlatformLevelInterruptController,
            0x1b => Self::RiscvPlatformLevelInterruptController,
            typ => Self::Reserved(typ),
        }
    }
}

struct Headers<'a>(&'a [u8]);

impl Headers<'_> {
    fn next_header_size(&self) -> Option<usize> {
        self.0
            .split_at_checked(size_of::<Header>())
            .and_then(|(header, _)| header.first())
            .map(|header| unsafe { &*(header as *const u8 as *const Header) })
            .map(Header::get_length)
    }
}

impl<'a> From<&'a [u8]> for Headers<'a> {
    fn from(interrupt_controller_structure: &'a [u8]) -> Self {
        Self(interrupt_controller_structure)
    }
}

impl<'a> Iterator for Headers<'a> {
    type Item = &'a Header;

    fn next(&mut self) -> Option<Self::Item> {
        let next_header_size: usize = self.next_header_size()?;
        let (header, remaining): (&[u8], &[u8]) = self.0.split_at_checked(next_header_size)?;
        let header: &u8 = header.first()?;
        self.0 = remaining;
        Some(unsafe { &*(header as *const u8 as *const Header) })
    }
}

struct HeadersMut<'a>(&'a mut [u8]);

impl HeadersMut<'_> {
    fn next_header_size(&self) -> Option<usize> {
        self.0
            .split_at_checked(size_of::<Header>())
            .and_then(|(header, _)| header.first())
            .map(|header| unsafe { &*(header as *const u8 as *const Header) })
            .map(Header::get_length)
    }
}

impl<'a> From<&'a mut [u8]> for HeadersMut<'a> {
    fn from(interrupt_controller_structure: &'a mut [u8]) -> Self {
        Self(interrupt_controller_structure)
    }
}

impl<'a> Iterator for HeadersMut<'a> {
    type Item = &'a mut Header;

    fn next(&mut self) -> Option<Self::Item> {
        let next_header_size: usize = self.next_header_size()?;
        let (header, tail): (&mut [u8], &mut [u8]) = take(&mut self.0)
            .split_at_mut_checked(next_header_size)
            .unwrap();
        self.0 = tail;
        let header: &mut u8 = header.first_mut().unwrap();
        Some(unsafe { &mut *(header as *mut u8 as *mut Header) })
    }
}

trait Structure: Debug {
    fn initialize(&mut self);
}
