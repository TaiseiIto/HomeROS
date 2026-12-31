#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Common {
    vendor_id: u16,
    device_id: u16,
    command: u16,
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
