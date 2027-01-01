use core::{
    fmt::{self, Debug, Formatter},
    slice::Iter,
};

/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.2.1 Base Address Registers
#[repr(transparent)]
pub struct Registers<const N: usize>([RegisterRaw; N]);

impl<const N: usize> Registers<N> {
    fn iter(&self) -> PrettyIterator<'_> {
        self.into()
    }
}

impl<const N: usize> Debug for Registers<N> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.debug_list().entries(self.iter()).finish()
    }
}

#[derive(Debug)]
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

struct PrettyIterator<'a>(Iter<'a, RegisterRaw>);

impl<'a, const N: usize> From<&'a Registers<N>> for PrettyIterator<'a> {
    fn from(Registers(registers): &'a Registers<N>) -> Self {
        Self(registers.as_slice().iter())
    }
}

impl Iterator for PrettyIterator<'_> {
    type Item = Pretty;

    fn next(&mut self) -> Option<Self::Item> {
        let register: &RegisterRaw = self.0.next()?;
        if let Ok(memory_32bit) = register.try_into() {
            let memory_32bit: Memory32Bit = memory_32bit;
            Some(memory_32bit.into())
        } else if let Ok(memory_64bit_low) = register.try_into() {
            let memory_64bit_low: Memory64BitLow = memory_64bit_low;
            let memory_64bit_high: Memory64BitHigh = self.0.next().unwrap().into();
            Some((memory_64bit_low, memory_64bit_high).into())
        } else if let Ok(io) = register.try_into() {
            let io: Io = io;
            Some(io.into())
        } else {
            None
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

impl Memory32Bit {
    fn check(self) -> Option<Self> {
        matches!(
            ((&self).into(), (&self).into()),
            (Type::Memory, MemoryType::Bits32)
        )
        .then_some(self)
    }
}

impl TryFrom<&RegisterRaw> for Memory32Bit {
    type Error = ();

    fn try_from(register_raw: &RegisterRaw) -> Result<Self, Self::Error> {
        unsafe { register_raw.read_memory() }
            .read_memory_32bit()
            .check()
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

impl Memory64BitLow {
    fn check(self) -> Option<Self> {
        matches!(
            ((&self).into(), (&self).into()),
            (Type::Memory, MemoryType::Bits64)
        )
        .then_some(self)
    }
}

impl TryFrom<&RegisterRaw> for Memory64BitLow {
    type Error = ();

    fn try_from(register_raw: &RegisterRaw) -> Result<Self, Self::Error> {
        unsafe { register_raw.read_memory() }
            .read_memory_64bit_low()
            .check()
            .ok_or(())
    }
}

#[io::register]
struct Memory64BitHigh {
    base_address: u32,
}

impl From<&RegisterRaw> for Memory64BitHigh {
    fn from(register_raw: &RegisterRaw) -> Self {
        unsafe { register_raw.read_memory() }.read_memory_64bit_high()
    }
}

/// # References
/// * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf) 7.5.1.2.1 Base Address Registers, Figure 7-10 Base Address Register for I/O
#[io::register]
struct Io {
    io_space_indicator: bool,
    __: bool,
    base_address: [bool; 30],
}

impl Io {
    fn check(self) -> Option<Self> {
        matches!((&self).into(), Type::Io).then_some(self)
    }
}

impl TryFrom<&RegisterRaw> for Io {
    type Error = ();

    fn try_from(register_raw: &RegisterRaw) -> Result<Self, Self::Error> {
        unsafe { register_raw.read_memory() }
            .read_io()
            .check()
            .ok_or(())
    }
}

enum Type {
    Memory,
    Io,
}

impl From<&Memory32Bit> for Type {
    fn from(memory_32bit: &Memory32Bit) -> Self {
        memory_32bit.read_memory_space_indicator_bit().into()
    }
}

impl From<&Memory64BitLow> for Type {
    fn from(memory_64bit_low: &Memory64BitLow) -> Self {
        memory_64bit_low.read_memory_space_indicator_bit().into()
    }
}

impl From<&Io> for Type {
    fn from(io: &Io) -> Self {
        io.read_io_space_indicator_bit().into()
    }
}

impl From<bool> for Type {
    fn from(typ: bool) -> Self {
        if typ { Self::Io } else { Self::Memory }
    }
}

enum MemoryType {
    Bits32,
    Bits64,
}

impl From<&Memory32Bit> for MemoryType {
    fn from(memory_32bit: &Memory32Bit) -> Self {
        memory_32bit.read_memory_type_shift().into()
    }
}

impl From<&Memory64BitLow> for MemoryType {
    fn from(memory_64bit_low: &Memory64BitLow) -> Self {
        memory_64bit_low.read_memory_type_shift().into()
    }
}

impl From<u32> for MemoryType {
    fn from(typ: u32) -> Self {
        match typ {
            0b00 => Self::Bits32,
            0b10 => Self::Bits64,
            _ => panic!("Unknown Type {:#x?}", typ),
        }
    }
}
