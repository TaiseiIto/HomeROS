//! # References
//! * [PCI Express Base Specification Revision 4.0 Version 0.3](https://raw.githubusercontent.com/osdev-jp/spec/refs/heads/main/PCI_Express_Base_4.0_Rev0.3_February19-2014.pdf)

#![no_std]

mod header;

#[repr(transparent)]
pub struct Ecam([Bus; 0x100]);

#[repr(transparent)]
struct Bus([Device; 0x20]);

#[repr(transparent)]
struct Device([Function; 0x8]);

#[repr(transparent)]
struct Function([u8; 0x1000]);
