use core::fmt::{Debug, Formatter, Result};

/// # References
/// * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.1 MP Floating Point Structure
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Structure {
    signature: [u8; 4],
}

impl Structure {
    fn get_signature(&self) -> &str {
        str::from_utf8(&self.signature[..]).unwrap()
    }
}

impl Debug for Structure {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Structure")
            .field("signature", &self.get_signature())
            .finish()
    }
}
