mod base_address;

use {
    super::Function,
    core::fmt::{self, Debug, Formatter},
};

/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.1 Type 0/1 Common Configuration Space
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Common {
    vendor_id: u16,
    device_id: u16,
    command: CommandRaw,
    status: StatusRaw,
    revision_id: u8,
    programming_interface: u8,
    sub_class_code: u8,
    base_class_code: u8,
    cache_line_size: u8,
    master_latency_timer: u8,
    header_type: HeaderTypeRaw,
    bist: BistRaw,
    reserved0: [u32; 9],
    capabilities_pointer: u8,
    reserved1: [u8; 7],
    interrupt_line: u8,
    interrupt_pin: u8,
    reserved2: u16,
}

const _: () = assert!(size_of::<Common>() == 0x40);

impl Common {
    fn check(&self) -> Option<&Self> {
        (self.vendor_id() != 0xffff).then_some(self)
    }

    fn get_command(&self) -> Command {
        self.command().into()
    }

    fn get_status(&self) -> Status {
        self.status().into()
    }

    fn get_header_type(&self) -> HeaderType {
        self.header_type().into()
    }

    fn type_specific(&self) -> TypeSpecific<'_> {
        self.into()
    }
}

impl Debug for Common {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Common")
            .field("vendor_id", &self.vendor_id())
            .field("device_id", &self.device_id())
            .field("command", &self.get_command())
            .field("status", &self.get_status())
            .field("revision_id", &self.revision_id())
            .field("programming_interface", &self.programming_interface())
            .field("sub_class_code", &self.sub_class_code())
            .field("base_class_code", &self.base_class_code())
            .field("cache_line_size", &self.cache_line_size())
            .field("master_latency_timer", &self.master_latency_timer())
            .field("header_type", &self.get_header_type())
            .field("bist", &self.bist())
            .field("capabilities_pointer", &self.capabilities_pointer())
            .field("interrupt_line", &self.interrupt_line())
            .field("interrupt_pin", &self.interrupt_pin())
            .field("type_specific", &self.type_specific())
            .finish()
    }
}

impl TryFrom<&Function> for &Common {
    type Error = ();

    fn try_from(function: &Function) -> Result<Self, Self::Error> {
        unsafe { &*(function as *const Function as *const Self) }
            .check()
            .ok_or(())
    }
}

/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.1.3 Command Register
#[io::register]
struct Command {
    io_space_enable: bool,
    memory_space_enable: bool,
    bus_master_enable: bool,
    special_sycle_enable: bool,
    memory_write_and_invalidate: bool,
    vga_palette_snoop: bool,
    parity_error_responce: bool,
    idsel_stepping_wait_cycle_control: bool,
    serr_enable: bool,
    fast_back_to_back_transactions_enable: bool,
    interrupt_disable: bool,
    __: [bool; 5],
}

/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.1.4 StatusRegister
#[io::register]
struct Status {
    immediate_readiness: bool,
    __: [bool; 2],
    interrupt_status: bool,
    capabilities_list: bool,
    capable_66mhz: bool,
    __: bool,
    fast_back_to_back_transactions_capable: bool,
    master_data_parity_error: bool,
    devsel_timing: [bool; 2],
    signaled_target_abort: bool,
    received_target_abort: bool,
    received_master_abort: bool,
    signaled_system_error: bool,
    detected_parity_error: bool,
}

/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.1.9 Header Type Register
#[io::register]
struct HeaderType {
    header_layout: [bool; 7],
    multi_function_device: bool,
}

enum Type {
    Zero,
    One,
}

impl From<&Common> for Type {
    fn from(common: &Common) -> Self {
        (&common.get_header_type()).into()
    }
}

impl From<&HeaderType> for Type {
    fn from(header_type: &HeaderType) -> Self {
        match header_type.read_header_layout_mask() {
            0 => Self::Zero,
            1 => Self::One,
            _ => panic!("Unknown Type {:#x?}", header_type),
        }
    }
}

/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.1.10 BIST Register
#[io::register]
struct Bist {
    completion_code: [bool; 4],
    __: [bool; 2],
    start_bist: bool,
    bist_capable: bool,
}

#[derive(Debug)]
enum TypeSpecific<'a> {
    Type0(&'a Type0),
    Type1(&'a Type1),
}

impl<'a> From<&'a Common> for TypeSpecific<'a> {
    fn from(common: &'a Common) -> Self {
        match common.into() {
            Type::Zero => Self::Type0(unsafe { &*(common as *const Common as *const Type0) }),
            Type::One => Self::Type1(unsafe { &*(common as *const Common as *const Type1) }),
        }
    }
}

/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.2 Type 0 Configuration Space Header
#[derive(packed::Accessor)]
#[repr(C, packed)]
struct Type0 {
    reserved0: [u32; 4],
    base_address_registers: base_address::Registers<6>,
    cardbus_cis_pointer: u32,
    subsystem_vendor_id: u16,
    subsystem_id: u16,
    expansion_rom: ExpansionRomRaw,
    reserved1: [u16; 5],
    min_gnt: u8,
    max_lat: u8,
}

const _: () = assert!(size_of::<Type0>() == 0x40);

impl Type0 {
    fn get_expansion_rom(&self) -> ExpansionRom {
        self.expansion_rom().into()
    }
}

impl Debug for Type0 {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Type0")
            .field("base_address_registers", &self.base_address_registers())
            .field("cardbus_cis_pointer", &self.cardbus_cis_pointer())
            .field("subsystem_vendor_id", &self.subsystem_vendor_id())
            .field("subsystem_id", &self.subsystem_id())
            .field("expansion_rom", &self.get_expansion_rom())
            .field("min_gnt", &self.min_gnt())
            .field("max_lat", &self.max_lat())
            .finish()
    }
}

/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.2.4 Expansion ROM Base Address Register
#[io::register]
struct ExpansionRom {
    enable: bool,
    validation_status: [bool; 3],
    validation_details: [bool; 4],
    __: [bool; 3],
    base_address: [bool; 21],
}

/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.3 Type 1 Configuration Space Header
#[derive(packed::Accessor)]
#[repr(C, packed)]
struct Type1 {
    reserved0: [u32; 4],
    base_address_registers: base_address::Registers<2>,
    primary_bus_number: u8,
    secondary_bus_number: u8,
    subordinate_bus_number: u8,
    secondary_latency_timer: u8,
    io_base: u8,
    io_limit: u8,
    secondary_status: SecondaryStatusRaw,
    memory_base: u16,
    memory_limit: u16,
    prefetchable_memory_base: u16,
    prefetchable_memory_limit: u16,
    prefetchable_memory_base_upper_32bits: u32,
    prefetchable_memory_limit_upper_32bits: u32,
    io_base_upper_16bits: u16,
    io_limit_upper_16bits: u16,
    reserved1: u32,
    expansion_rom: ExpansionRomRaw,
    reserved2: u16,
    bridge_control: BridgeControlRaw,
}

const _: () = assert!(size_of::<Type1>() == 0x40);

impl Type1 {
    fn get_secondary_status(&self) -> SecondaryStatus {
        self.secondary_status().into()
    }

    fn get_expansion_rom(&self) -> ExpansionRom {
        self.expansion_rom().into()
    }

    fn get_bridge_control(&self) -> BridgeControl {
        self.bridge_control().into()
    }
}

impl Debug for Type1 {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Type1")
            .field("base_address_registers", &self.base_address_registers())
            .field("primary_bus_number", &self.primary_bus_number())
            .field("secondary_bus_number", &self.secondary_bus_number())
            .field("subordinate_bus_number", &self.subordinate_bus_number())
            .field("secondary_latency_timer", &self.secondary_latency_timer())
            .field("io_base", &self.io_base())
            .field("io_limit", &self.io_limit())
            .field("secondary_status", &self.get_secondary_status())
            .field("memory_base", &self.memory_base())
            .field("memory_limit", &self.memory_limit())
            .field("prefetchable_memory_base", &self.prefetchable_memory_base())
            .field(
                "prefetchable_memory_limit",
                &self.prefetchable_memory_limit(),
            )
            .field(
                "prefetchable_memory_base_upper_32bits",
                &self.prefetchable_memory_base_upper_32bits(),
            )
            .field(
                "prefetchable_memory_limit_upper_32bits",
                &self.prefetchable_memory_limit_upper_32bits(),
            )
            .field("io_base_upper_16bits", &self.io_base_upper_16bits())
            .field("io_limit_upper_16bits", &self.io_limit_upper_16bits())
            .field("expansion_rom", &self.get_expansion_rom())
            .field("bridge_control", &self.get_bridge_control())
            .finish()
    }
}

/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.3.7 Secondary Status Register
#[io::register]
struct SecondaryStatus {
    __: [bool; 5],
    capable_66mhz: bool,
    __: bool,
    fast_back_to_back_transactions_capable: bool,
    master_data_parity_error: bool,
    devsel_timing: [bool; 2],
    signaled_target_abort: bool,
    received_target_abort: bool,
    received_master_abort: bool,
    received_system_error: bool,
    detected_parity_error: bool,
}

/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.3.13 Bridge Control Register
#[io::register]
struct BridgeControl {
    parity_error_response_enable: bool,
    serr_enable: bool,
    isa_enable: bool,
    vga_enable: bool,
    vga_16bit_decode: bool,
    master_abort_mode: bool,
    secondary_bus_reset: bool,
    fast_back_to_back_transactions_enable: bool,
    primary_discard_timer: bool,
    secondary_discard_timer: bool,
    discard_timer_status: bool,
    discard_timer_serr_enable: bool,
    __: [bool; 4],
}
