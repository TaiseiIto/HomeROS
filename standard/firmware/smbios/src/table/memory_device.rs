use crate::Header;

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.18 Memory Device (Type 17)
#[derive(packed::Accessor, table::Table)]
#[repr(C, packed)]
pub struct Table {
    header: Header,
    physical_memory_array_handle: u16,
    memory_error_information_handle: u16,
    total_width: u16,
    data_width: u16,
    size: u16,
    #[debug_type(FormFactor)]
    form_factor: u8,
    device_set: u8,
    #[string]
    device_locator: u8,
    #[string]
    bank_locator: u8,
    #[debug_type(Type)]
    memory_type: u8,
    #[debug_type(TypeDetail)]
    type_detail: TypeDetailRaw,
    speed: u16,
    #[string]
    manufacturer: u8,
    #[string]
    serial_number: u8,
    #[string]
    asset_tag: u8,
    #[string]
    part_number: u8,
    attributes: u8,
    extended_size: u32,
    configured_memory_speed: u16,
    minimum_voltage: u16,
    maximum_voltage: u16,
    configured_voltage: u16,
    memory_technology: u8,
    memory_operating_mode_capability: u16,
    #[string]
    firmware_version: u8,
    module_manufacturer_id: u16,
    module_product_id: u16,
    memory_subsystem_controller_manufacturer_id: u16,
    memory_subsystem_controller_product_id: u16,
    non_volatile_size: u64,
    volatile_size: u64,
    cache_size: u64,
    local_size: u64,
    extended_speed: u32,
    extended_configured_memory_speed: u32,
    pmic0_manufacturer_id: u16,
    pmic0_revision_number: u16,
    rcd_manufacturer_id: u16,
    rcd_revision_number: u16,
}

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.18.1 Memory Device - Form Factor
#[derive(Debug)]
enum FormFactor {
    Other,
    Unknown,
    Simm,
    Sip,
    Chip,
    Dip,
    Zip,
    ProprietaryCard,
    Dimm,
    Tsop,
    RowOfChips,
    Rimm,
    Sodimm,
    Srimm,
    Fbdimm,
    Die,
    Camm,
    Cudimm,
    Csodimm,
}

impl From<u8> for FormFactor {
    fn from(form_factor: u8) -> Self {
        match form_factor {
            0x01 => Self::Other,
            0x02 => Self::Unknown,
            0x03 => Self::Simm,
            0x04 => Self::Sip,
            0x05 => Self::Chip,
            0x06 => Self::Dip,
            0x07 => Self::Zip,
            0x08 => Self::ProprietaryCard,
            0x09 => Self::Dimm,
            0x0a => Self::Tsop,
            0x0b => Self::RowOfChips,
            0x0c => Self::Rimm,
            0x0d => Self::Sodimm,
            0x0e => Self::Srimm,
            0x0f => Self::Fbdimm,
            0x10 => Self::Die,
            0x11 => Self::Camm,
            0x12 => Self::Cudimm,
            0x13 => Self::Csodimm,
            _ => panic!(),
        }
    }
}

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.18.2 Memory Device - Type
#[derive(Debug)]
enum Type {
    Other,
    Unknown,
    Dram,
    Edram,
    Vram,
    Sram,
    Ram,
    Rom,
    Flash,
    Eeprom,
    Feprom,
    Eprom,
    Cdram,
    Dram3,
    Sdram,
    Sgram,
    Rdram,
    Ddr,
    Ddr2,
    Ddr2Fbdimm,
    Reserved(u8),
    Ddr3,
    Fbd2,
    Ddr4,
    Lpddr,
    Lpddr2,
    Lpddr3,
    Lpddr4,
    LogicalNonVolatileDevice,
    Hbm,
    Hbm2,
    Ddr5,
    Lpddr5,
    Hbm3,
    Mrdimm,
    Lpddr6,
}

impl From<u8> for Type {
    fn from(typ: u8) -> Self {
        match typ {
            0x01 => Self::Other,
            0x02 => Self::Unknown,
            0x03 => Self::Dram,
            0x04 => Self::Edram,
            0x05 => Self::Vram,
            0x06 => Self::Sram,
            0x07 => Self::Ram,
            0x08 => Self::Rom,
            0x09 => Self::Flash,
            0x0a => Self::Eeprom,
            0x0b => Self::Feprom,
            0x0c => Self::Eprom,
            0x0d => Self::Cdram,
            0x0e => Self::Dram3,
            0x0f => Self::Sdram,
            0x10 => Self::Sgram,
            0x11 => Self::Rdram,
            0x12 => Self::Ddr,
            0x13 => Self::Ddr2,
            0x14 => Self::Ddr2Fbdimm,
            0x15..=0x17 => Self::Reserved(typ),
            0x18 => Self::Ddr3,
            0x19 => Self::Fbd2,
            0x1a => Self::Ddr4,
            0x1b => Self::Lpddr,
            0x1c => Self::Lpddr2,
            0x1d => Self::Lpddr3,
            0x1e => Self::Lpddr4,
            0x1f => Self::LogicalNonVolatileDevice,
            0x20 => Self::Hbm,
            0x21 => Self::Hbm2,
            0x22 => Self::Ddr5,
            0x23 => Self::Lpddr5,
            0x24 => Self::Hbm3,
            0x25 => Self::Mrdimm,
            0x26 => Self::Lpddr6,
            _ => panic!(),
        }
    }
}

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.18.3 Memory Device - Type Detail
#[io::register]
struct TypeDetail {
    __: bool,
    other: bool,
    unkown: bool,
    fast_paged: bool,
    static_column: bool,
    pseudo_static: bool,
    rambus: bool,
    synchronous: bool,
    cmos: bool,
    edo: bool,
    window_dram: bool,
    cache_dram: bool,
    non_volatile: bool,
    registered: bool,
    unbuffered: bool,
    lrdimm: bool,
}
