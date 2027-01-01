/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.2.1 Base Address Registers
#[repr(transparent)]
pub struct Registers<const N: usize>([RegisterRaw; N]);

#[io::overlap]
union Register {
    memory_32bit: Memory32Bit,
    memory_64bit_low: Memory64BitLow,
    memory_64bit_high: Memory64BitHigh,
    io: Io,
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
struct Memory64BitLow {
    memory_space_indicator: bool,
    memory_type: [bool; 2],
    prefetchable: bool,
    base_address: [bool; 28],
}

#[io::register]
struct Memory64BitHigh {
    base_address: u32,
}

/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.2.1 Base Address Registers, Figure 7-10 Base Address Register for I/O
#[io::register]
struct Io {
    io_space_indicator: bool,
    __: bool,
    base_address: [bool; 30],
}
