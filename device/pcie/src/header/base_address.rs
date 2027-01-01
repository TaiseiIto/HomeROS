/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.2.1 Base Address Registers
#[repr(transparent)]
pub struct Registers<const N: usize>([RegisterRaw; N]);

enum Pretty {
    Memory { prefetchable: bool, address: usize },
    Io { address: u32 },
}

impl From<Io> for Pretty {
    fn from(io: Io) -> Self {
        Self::Io {
            address: io.read_base_address_mask(),
        }
    }
}

impl From<Memory32Bit> for Pretty {
    fn from(memory_32bit: Memory32Bit) -> Self {
        Self::Memory {
            prefetchable: memory_32bit.read_prefetchable_bit(),
            address: memory_32bit.read_base_address_mask() as usize,
        }
    }
}

impl From<(Memory64BitLow, Memory64BitHigh)> for Pretty {
    fn from((low, high): (Memory64BitLow, Memory64BitHigh)) -> Self {
        Self::Memory {
            prefetchable: low.read_prefetchable_bit(),
            address: ((high.read_base_address_mask() as usize) << 32)
                + (low.read_base_address_mask() as usize),
        }
    }
}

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

impl TryFrom<&RegisterRaw> for Memory32Bit {
    type Error = ();

    fn try_from(register_raw: &RegisterRaw) -> Result<Self, Self::Error> {
        let memory_32bit: Self = unsafe { register_raw.read_memory() }.read_memory_32bit();
        (!memory_32bit.read_memory_space_indicator_bit()
            && memory_32bit.read_memory_type_shift() == 0b00)
            .then_some(memory_32bit)
            .ok_or(())
    }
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

impl TryFrom<&RegisterRaw> for Memory64BitLow {
    type Error = ();

    fn try_from(register_raw: &RegisterRaw) -> Result<Self, Self::Error> {
        let memory_64bit: Self = unsafe { register_raw.read_memory() }.read_memory_64bit_low();
        (!memory_64bit.read_memory_space_indicator_bit()
            && memory_64bit.read_memory_type_shift() == 0x10)
            .then_some(memory_64bit)
            .ok_or(())
    }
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
