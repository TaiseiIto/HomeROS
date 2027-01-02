pub mod baseboard_information;
pub mod cache_information;
pub mod memory;
pub mod oem;
pub mod physical_memory_array;
pub mod platform_firmware_information;
pub mod port_connector_information;
pub mod processor_information;
pub mod system;

use {
    crate::{Header, header},
    core::fmt::Debug,
};

pub trait Table: Debug {}

pub struct List<'a>(header::List<'a>);

impl<'a> From<header::List<'a>> for List<'a> {
    fn from(header_list: header::List<'a>) -> Self {
        Self(header_list)
    }
}

impl<'a> Iterator for List<'a> {
    type Item = &'a dyn Table;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(Header::table)
    }
}
