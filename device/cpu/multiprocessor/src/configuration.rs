mod base;
mod extended;

use {
    alloc::vec::Vec,
    core::{
        fmt::{Debug, Formatter, Result},
        marker::PhantomData,
        mem::offset_of,
        slice::from_raw_parts,
    },
    interrupt::apic,
};

/// # References
/// * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.2 MP Configuration Table Header
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Header {
    signature: [u8; 4],
    base_table_length: u16,
    spec_rev: u8,
    checksum: u8,
    oem_id: [u8; 8],
    product_id: [u8; 12],
    oem_table_pointer: u32,
    oem_table_size: u16,
    entry_count: u16,
    address_of_local_apic: u32,
    extended_table_length: u16,
    extended_table_checksum: u8,
    reserved: u8,
    base_table: PhantomData<u8>,
}

impl Header {
    pub fn initialize(&self) {
        for entry in self.get_base_table() {
            entry.initialize();
        }
    }

    fn get_base_table<'a>(&'a self) -> Vec<base::EntryRef<'a>> {
        let base_table: base::Table = unsafe {
            from_raw_parts(
                &self.base_table as *const PhantomData<u8> as *const u8,
                self.get_base_table_length(),
            )
        }
        .into();
        base_table.collect()
    }

    fn get_base_table_length(&self) -> usize {
        self.base_table_length() as usize - offset_of!(Self, base_table)
    }

    fn get_extended_table<'a>(&'a self) -> Vec<extended::EntryRef<'a>> {
        let extended_table: extended::Table = unsafe {
            from_raw_parts(
                (&self.base_table as *const PhantomData<u8> as *const u8)
                    .add(self.get_base_table_length()),
                self.get_extended_table_length(),
            )
        }
        .into();
        extended_table.collect()
    }

    fn get_extended_table_length(&self) -> usize {
        self.extended_table_length() as usize
    }

    fn get_oem_id(&self) -> &str {
        str::from_utf8(&self.oem_id[..]).unwrap()
    }

    fn get_product_id(&self) -> &str {
        str::from_utf8(&self.product_id[..]).unwrap()
    }

    fn get_signature(&self) -> &str {
        str::from_utf8(&self.signature[..]).unwrap()
    }

    fn local_apic(&self) -> &apic::local::Registers {
        unsafe { &*(self.address_of_local_apic() as usize as *const apic::local::Registers) }
    }
}

impl Debug for Header {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Header")
            .field("signature", &self.get_signature())
            .field("base_table_length", &self.base_table_length())
            .field("spec_rev", &self.spec_rev())
            .field("checksum", &self.checksum())
            .field("oem_id", &self.get_oem_id())
            .field("product_id", &self.get_product_id())
            .field("oem_table_pointer", &self.oem_table_pointer())
            .field("oem_table_size", &self.oem_table_size())
            .field("entry_count", &self.entry_count())
            .field("local_apic", &self.local_apic())
            .field("extended_table_length", &self.extended_table_length())
            .field("extended_table_checksum", &self.extended_table_checksum())
            .field("base_table", &self.get_base_table())
            .field("extended_table", &self.get_extended_table())
            .finish()
    }
}
