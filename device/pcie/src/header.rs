/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.1 Type 0/1 Common Configuration Space
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Common {
    vendor_id: u16,
    device_id: u16,
    command: CommandRaw,
    status: u16,
    revision_id: u8,
    class_code: [u8; 3],
    cache_line_size: u8,
    master_latency_timer: u8,
    header_type: u8,
    bist: u8,
    reserved0: [u32; 9],
    capabilities_pointer: u8,
    reserved1: [u8; 7],
    interrupt_line: u8,
    interrupt_pin: u8,
    reserved2: u16,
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
