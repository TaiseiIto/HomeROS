use {
    super::configuration::Header,
    core::fmt::{Debug, Formatter, Result},
};

/// # References
/// * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.1 MP Floating Point Structure
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Structure {
    signature: [u8; 4],
    physical_address_pointer: u32,
    length: u8,
    spec_rev: u8,
    checksum: u8,
    mp_feature_information_byte1: u8,
    mp_feature_information_byte2: MpFeatureInformationByte2Raw,
    mp_feature_information_bytes: [u8; 3],
}

impl Structure {
    pub fn initialize(&self) {
        self.configuration_table().initialize()
    }

    fn configuration_table(&self) -> &Header {
        unsafe { &*(self.physical_address_pointer() as usize as *const Header) }
    }

    fn get_mp_feature_information_byte2(&self) -> MpFeatureInformationByte2 {
        self.mp_feature_information_byte2().into()
    }

    fn get_signature(&self) -> &str {
        str::from_utf8(&self.signature[..]).unwrap()
    }
}

impl Debug for Structure {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Structure")
            .field("signature", &self.get_signature())
            .field("configuration_table", &self.configuration_table())
            .field("length", &self.length())
            .field("spec_rev", &self.spec_rev())
            .field("checksum", &self.checksum())
            .field(
                "mp_feature_information_byte1",
                &self.mp_feature_information_byte1(),
            )
            .field(
                "mp_feature_information_byte2",
                &self.get_mp_feature_information_byte2(),
            )
            .field(
                "mp_feature_information_bytes",
                &self.mp_feature_information_bytes(),
            )
            .finish()
    }
}

#[io::register]
struct MpFeatureInformationByte2 {
    __: [bool; 7],
    imcrp: bool,
}
