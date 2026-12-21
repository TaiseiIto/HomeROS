use {
    super::Header,
    crate::machine::{language::TermList, tree::Node},
    core::{
        fmt::{Debug, Formatter, Result},
        marker::PhantomData,
        mem::offset_of,
        slice::from_raw_parts,
    },
};

/// # References
/// * [Secondary System Description Table (SSDT)](https://uefi.org/htmlspecs/ACPI_Spec_6_4_html/05_ACPI_Software_Programming_Model/ACPI_Software_Programming_Model.html#secondary-system-description-table-ssdt)
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Table {
    header: Header,
    definition_block: PhantomData<u8>,
}

impl Table {
    fn get_definition_block(&self) -> TermList {
        let definition_block: *const u8 =
            &self.definition_block as *const PhantomData<u8> as *const u8;
        let length: usize = self.header.length() - offset_of!(Self, definition_block);
        unsafe { from_raw_parts(definition_block, length) }.into()
    }
}

impl Debug for Table {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        let definition_block: TermList = self.get_definition_block();
        formatter
            .debug_struct("Table")
            .field("header", &self.header())
            .field("definition_block", &self.get_definition_block())
            .finish()
    }
}

impl super::Table for Table {
    fn initialize(&mut self) {}
}
