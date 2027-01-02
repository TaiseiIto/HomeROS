use {
    crate::Header,
    core::{marker::PhantomData, slice::from_raw_parts},
};

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.10 System Slots (Type 9)
#[derive(packed::Accessor, table::Table)]
#[print(get_peer_groups, get_footer)]
#[repr(C, packed)]
pub struct Table {
    header: Header,
    #[string]
    designation: u8,
    #[debug_type(Type)]
    typ: u8,
    #[debug_type(SlotDataBusWidth)]
    slot_data_bus_width: u8,
    #[debug_type(CurrentUsage)]
    current_usage: u8,
    #[debug_type(Length)]
    length: u8,
    id: u16,
    #[debug_type(Characteristics1)]
    characteristics1: Characteristics1Raw,
    #[debug_type(Characteristics2)]
    characteristics2: Characteristics2Raw,
    segment_group_number: u16,
    bus_number: u8,
    #[debug_type(DeviceFunctionNumber)]
    device_function_number: DeviceFunctionNumberRaw,
    data_bus_width: u8,
    peer_grouping_count: u8,
    peer_groups: PhantomData<u8>,
}

impl Table {
    fn get_peer_groups(&self) -> &[u8] {
        unsafe {
            from_raw_parts(
                &self.peer_groups as *const PhantomData<u8> as *const u8,
                self.peer_grouping_count() as usize,
            )
        }
    }

    fn get_footer(&self) -> &Footer {
        unsafe {
            &*((&self.peer_groups as *const PhantomData<u8>)
                .byte_add(self.peer_grouping_count() as usize) as *const Footer)
        }
    }
}

#[derive(Debug, packed::Accessor)]
#[repr(C, packed)]
struct Footer {
    information: u8,
    physical_width: u8,
    pitch: u16,
    height: u8,
}

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.10.1 System Slots - Slot Type
#[derive(Debug)]
enum Type {
    Other,
    Unknown,
    Isa,
    Mca,
    Eisa,
    Pci,
    PcCard,
    VlVesa,
    Proprietary,
    ProcessorCard,
    ProprietaryMemoryCard,
    IoRiserCard,
    NuBus,
    Pci66MhzCapable,
    Agp,
    Agp2X,
    Agp4X,
    PciX,
    Agp8X,
    M2Socket1Dp,
    M2Socket1Sd,
    M2Socket2,
    M2Socket3,
    MxmType1,
    MxmType2,
    MxmType3StandardConnector,
    MxmType3HeConnector,
    MxmType4,
    Mxm30TypeA,
    Mxm30TypeB,
    PciExpressGen2Sff8639,
    PciExpressGen3Sff8639,
    PciExpressMini52PinWithBottomSideKeepOuts,
    PciExpressMini52PinWithoutBottomSideKeepOuts,
    PciExpressMini76Pin,
    PciExpressGen4Sff8639,
    PciExpressGen5Sff8639,
    OcpNic30Sff,
    OcpNic30Lff,
    OcpNicPriorTo30,
    CxlFlexbus10,
    Pc98C20,
    Pc98C24,
    Pc98E,
    Pc98LocalBus,
    Pc98Card,
    PciExpress,
    PciExpressX1,
    PciExpressX2,
    PciExpressX4,
    PciExpressX8,
    PciExpressX16,
    PciExpressGen2,
    PciExpressGen2X1,
    PciExpressGen2X2,
    PciExpressGen2X4,
    PciExpressGen2X8,
    PciExpressGen2X16,
    PciExpressGen3,
    PciExpressGen3X1,
    PciExpressGen3X2,
    PciExpressGen3X4,
    PciExpressGen3X8,
    PciExpressGen3X16,
    PciExpressGen4,
    PciExpressGen4X1,
    PciExpressGen4X2,
    PciExpressGen4X4,
    PciExpressGen4X8,
    PciExpressGen4X16,
    PciExpressGen5,
    PciExpressGen5X1,
    PciExpressGen5X2,
    PciExpressGen5X4,
    PciExpressGen5X8,
    PciExpressGen5X16,
    PciExpressGen6,
    EdsffE1,
    EdsffE3,
}

impl From<u8> for Type {
    fn from(typ: u8) -> Self {
        match typ {
            0x01 => Self::Other,
            0x02 => Self::Unknown,
            0x03 => Self::Isa,
            0x04 => Self::Mca,
            0x05 => Self::Eisa,
            0x06 => Self::Pci,
            0x07 => Self::PcCard,
            0x08 => Self::VlVesa,
            0x09 => Self::Proprietary,
            0x0a => Self::ProcessorCard,
            0x0b => Self::ProprietaryMemoryCard,
            0x0c => Self::IoRiserCard,
            0x0d => Self::NuBus,
            0x0e => Self::Pci66MhzCapable,
            0x0f => Self::Agp,
            0x10 => Self::Agp2X,
            0x11 => Self::Agp4X,
            0x12 => Self::PciX,
            0x13 => Self::Agp8X,
            0x14 => Self::M2Socket1Dp,
            0x15 => Self::M2Socket1Sd,
            0x16 => Self::M2Socket2,
            0x17 => Self::M2Socket3,
            0x18 => Self::MxmType1,
            0x19 => Self::MxmType2,
            0x1a => Self::MxmType3StandardConnector,
            0x1b => Self::MxmType3HeConnector,
            0x1c => Self::MxmType4,
            0x1d => Self::Mxm30TypeA,
            0x1e => Self::Mxm30TypeB,
            0x1f => Self::PciExpressGen2Sff8639,
            0x20 => Self::PciExpressGen3Sff8639,
            0x21 => Self::PciExpressMini52PinWithBottomSideKeepOuts,
            0x22 => Self::PciExpressMini52PinWithoutBottomSideKeepOuts,
            0x23 => Self::PciExpressMini76Pin,
            0x24 => Self::PciExpressGen4Sff8639,
            0x25 => Self::PciExpressGen5Sff8639,
            0x26 => Self::OcpNic30Sff,
            0x27 => Self::OcpNic30Lff,
            0x28 => Self::OcpNicPriorTo30,
            0x30 => Self::CxlFlexbus10,
            0xa0 => Self::Pc98C20,
            0xa1 => Self::Pc98C24,
            0xa2 => Self::Pc98E,
            0xa3 => Self::Pc98LocalBus,
            0xa4 => Self::Pc98Card,
            0xa5 => Self::PciExpress,
            0xa6 => Self::PciExpressX1,
            0xa7 => Self::PciExpressX2,
            0xa8 => Self::PciExpressX4,
            0xa9 => Self::PciExpressX8,
            0xaa => Self::PciExpressX16,
            0xab => Self::PciExpressGen2,
            0xac => Self::PciExpressGen2X1,
            0xad => Self::PciExpressGen2X2,
            0xae => Self::PciExpressGen2X4,
            0xaf => Self::PciExpressGen2X8,
            0xb0 => Self::PciExpressGen2X16,
            0xb1 => Self::PciExpressGen3,
            0xb2 => Self::PciExpressGen3X1,
            0xb3 => Self::PciExpressGen3X2,
            0xb4 => Self::PciExpressGen3X4,
            0xb5 => Self::PciExpressGen3X8,
            0xb6 => Self::PciExpressGen3X16,
            0xb8 => Self::PciExpressGen4,
            0xb9 => Self::PciExpressGen4X1,
            0xba => Self::PciExpressGen4X2,
            0xbb => Self::PciExpressGen4X4,
            0xbc => Self::PciExpressGen4X8,
            0xbd => Self::PciExpressGen4X16,
            0xbe => Self::PciExpressGen5,
            0xbf => Self::PciExpressGen5X1,
            0xc0 => Self::PciExpressGen5X2,
            0xc1 => Self::PciExpressGen5X4,
            0xc2 => Self::PciExpressGen5X8,
            0xc3 => Self::PciExpressGen5X16,
            0xc4 => Self::PciExpressGen6,
            0xc5 => Self::EdsffE1,
            0xc6 => Self::EdsffE3,
            _ => panic!(),
        }
    }
}

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.10.2 System Slots - Slot Data Bus Width
#[derive(Debug)]
enum SlotDataBusWidth {
    Other,
    Unknown,
    Bit8,
    Bit16,
    Bit32,
    Bit64,
    Bit128,
    X1,
    X2,
    X4,
    X8,
    X12,
    X16,
    X32,
}

impl From<u8> for SlotDataBusWidth {
    fn from(data_bus_width: u8) -> Self {
        match data_bus_width {
            0x01 => Self::Other,
            0x02 => Self::Unknown,
            0x03 => Self::Bit8,
            0x04 => Self::Bit16,
            0x05 => Self::Bit32,
            0x06 => Self::Bit64,
            0x07 => Self::Bit128,
            0x08 => Self::X1,
            0x09 => Self::X2,
            0x0a => Self::X4,
            0x0b => Self::X8,
            0x0c => Self::X12,
            0x0d => Self::X16,
            0x0e => Self::X32,
            _ => panic!(),
        }
    }
}

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.10.3 System Slots - Current Usage
#[derive(Debug)]
enum CurrentUsage {
    Other,
    Unknown,
    Available,
    InUse,
    Unavailable,
}

impl From<u8> for CurrentUsage {
    fn from(current_usage: u8) -> Self {
        match current_usage {
            0x01 => Self::Other,
            0x02 => Self::Unknown,
            0x03 => Self::Available,
            0x04 => Self::InUse,
            0x05 => Self::Unavailable,
            _ => panic!(),
        }
    }
}

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.10.4 System Slots - Slot Length
#[derive(Debug)]
enum Length {
    Other,
    Unknown,
    Short,
    Long,
    Drive25,
    Drive35,
}

impl From<u8> for Length {
    fn from(length: u8) -> Self {
        match length {
            0x01 => Self::Other,
            0x02 => Self::Unknown,
            0x03 => Self::Short,
            0x04 => Self::Long,
            0x05 => Self::Drive25,
            0x06 => Self::Drive35,
            _ => panic!(),
        }
    }
}

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.10.6 System Slots - Characteristics1
#[io::register]
struct Characteristics1 {
    characteristics_unknown: bool,
    provides_50_volts: bool,
    provides_33_volts: bool,
    shared_with_another_slot: bool,
    pccard_slot_supports_pccard16: bool,
    pccard_slot_supports_cardbus: bool,
    pccard_slot_supports_zoom_video: bool,
    pccard_slot_supports_model_ring_resume: bool,
}

/// # References
/// * [SMBIOS Specification](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.10.0.pdf) 7.10.7 System Slots - Characteristics2
#[io::register]
struct Characteristics2 {
    pme_signal: bool,
    supports_hot_plub_devices: bool,
    supports_smbus_signal: bool,
    pcie_slot_supports_bifurcation: bool,
    slot_supports_acync_surprice_removel: bool,
    flexbus_slot_cxl10_capable: bool,
    flexbus_slot_cxl20_capable: bool,
    flexbus_slot_cxl30_capable: bool,
}

#[io::register]
struct DeviceFunctionNumber {
    function: [bool; 3],
    device: [bool; 5],
}
