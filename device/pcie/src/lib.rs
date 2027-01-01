//! # References
//! * [PCI Express Base Specification Revision 5.0 Version 1.0](https://unibog.com/uvm/specs/PCI%205.pdf)

#![no_std]

mod header;

use {
    core::fmt::{Debug, Formatter, Result},
    header::Common as Header,
};

#[repr(transparent)]
pub struct Ecam([Bus; 0x100]);

#[repr(transparent)]
struct Bus([Device; 0x20]);

#[repr(transparent)]
struct Device([Function; 0x8]);

#[repr(transparent)]
struct Function([u8; 0x1000]);

impl Function {
    fn header(&self) -> Option<&Header> {
        self.try_into().ok()
    }
}

impl Debug for Function {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Function")
            .field("header", &self.header())
            .finish()
    }
}
