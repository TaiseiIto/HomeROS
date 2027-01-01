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

/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.1.10 BIST Register
#[io::register]
struct Bist {
    completion_code: [bool; 4],
    __: [bool; 2],
    start_bist: bool,
    bist_capable: bool,
}

/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.2 Type 0 Configuration Space Header
#[derive(packed::Accessor)]
#[repr(C, packed)]
struct Type0 {
    reserved0: [u32; 4],
    base_address_registers: BaseAddressRegisters<6>,
    cardbus_cis_pointer: u32,
    subsystem_vendor_id: u16,
    subsystem_id: u16,
    expansion_rom: ExpansionRomRaw,
    reserved1: [u16; 5],
    min_gnt: u8,
    max_lat: u8,
}

const _: () = assert!(size_of::<Type0>() == 0x40);

/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.2.1 Base Address Registers
#[repr(transparent)]
struct BaseAddressRegisters<const N: usize>([u32; N]);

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
