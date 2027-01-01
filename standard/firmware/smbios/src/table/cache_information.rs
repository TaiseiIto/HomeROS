use crate::Header;

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.8 Cache Information (Type 7)
#[derive(packed::Accessor, table::Table)]
#[repr(C, packed)]
pub struct Table {
    header: Header,
    #[string]
    socket_designation: u8,
    #[debug_type(Configuration)]
    configuration: ConfigurationRaw,
    #[debug_type(Size)]
    maximum_cache: SizeRaw,
    #[debug_type(Size)]
    installed: SizeRaw,
    #[debug_type(SramType)]
    supported: SramTypeRaw,
    #[debug_type(SramType)]
    current: SramTypeRaw,
    cache_speed: u8,
    #[debug_type(ErrorCorrectionType)]
    error_correction_type: u8,
    #[debug_type(SystemCacheType)]
    system_cache_type: u8,
    #[debug_type(Associativity)]
    associativity: u8,
    #[debug_type(Size2)]
    maximum_cache2: Size2Raw,
    #[debug_type(Size2)]
    installed_cache2: Size2Raw,
}

#[io::register]
struct Configuration {
    level: [bool; 3],
    socketed: bool,
    __: bool,
    location: [bool; 2],
    enabled: bool,
    operational_mode: [bool; 2],
    __: [bool; 6],
}

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.8.1 Cache Information - Maximum Cache Size and Installed Size
#[io::register]
struct Size {
    size: [bool; 15],
    granularity: bool,
}

#[io::register]
struct Size2 {
    size: [bool; 31],
    granuarity: bool,
}

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.8.2 Cache Information - SRAM Type
#[io::register]
struct SramType {
    other: bool,
    unknown: bool,
    non_burst: bool,
    burst: bool,
    pipeline_burst: bool,
    synchronous: bool,
    asynchronous: bool,
    __: [bool; 9],
}

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.8.3 Cache Information - Error Correction Type
#[derive(Debug)]
enum ErrorCorrectionType {
    Other,
    Unknown,
    None,
    Parity,
    SingleBitEcc,
    MultiBitEcc,
}

impl From<u8> for ErrorCorrectionType {
    fn from(error_correction_type: u8) -> Self {
        match error_correction_type {
            0x01 => Self::Other,
            0x02 => Self::Unknown,
            0x03 => Self::None,
            0x04 => Self::Parity,
            0x05 => Self::SingleBitEcc,
            0x06 => Self::MultiBitEcc,
            _ => panic!(),
        }
    }
}

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.8.4 Cache Information - System Cache Type
#[derive(Debug)]
enum SystemCacheType {
    Other,
    Unknown,
    Instruction,
    Data,
    Unified,
}

impl From<u8> for SystemCacheType {
    fn from(system_cache_type: u8) -> Self {
        match system_cache_type {
            0x01 => Self::Other,
            0x02 => Self::Unknown,
            0x03 => Self::Instruction,
            0x04 => Self::Data,
            0x05 => Self::Unified,
            _ => panic!(),
        }
    }
}

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.8.5 Cache Information - Associativity
#[derive(Debug)]
enum Associativity {
    Other,
    Unknown,
    DirectMapped,
    Way2,
    Way4,
    Fully,
    Way8,
    Way16,
    Way12,
    Way24,
    Way32,
    Way48,
    Way64,
    Way20,
}

impl From<u8> for Associativity {
    fn from(associativity: u8) -> Self {
        match associativity {
            0x01 => Self::Other,
            0x02 => Self::Unknown,
            0x03 => Self::DirectMapped,
            0x04 => Self::Way2,
            0x05 => Self::Way4,
            0x06 => Self::Fully,
            0x07 => Self::Way8,
            0x08 => Self::Way16,
            0x09 => Self::Way12,
            0x0a => Self::Way24,
            0x0b => Self::Way32,
            0x0c => Self::Way48,
            0x0d => Self::Way64,
            0x0e => Self::Way20,
            _ => panic!(),
        }
    }
}
