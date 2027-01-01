/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.2.1 Base Address Registers
#[repr(transparent)]
pub struct Registers<const N: usize>([u32; N]);

enum Register {
    Memory32Bit(Memory32Bit),
    Memory64Bit(Memory64Bit),
    Io(Io),
}

/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.2.1 Base Address Registers, Figure 7-11 Base Address Register for Memory
#[io::register]
struct Memory32Bit {
    memory_space_indicator: bool,
    memory_type: [bool; 2],
    prefetchable: bool,
    base_address: [bool; 28],
}

/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.2.1 Base Address Registers, Figure 7-11 Base Address Register for Memory
#[io::register]
struct Memory64Bit {
    memory_space_indicator: bool,
    memory_type: [bool; 2],
    prefetchable: bool,
    base_address: [bool; 60],
}

/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.2.1 Base Address Registers, Figure 7-10 Base Address Register for I/O
#[io::register]
struct Io {
    io_space_indicator: bool,
    __: bool,
    base_address: [bool; 30],
}
