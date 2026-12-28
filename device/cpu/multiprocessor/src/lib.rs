#![no_std]

#[cfg(target_arch = "x86_64")]
extern crate alloc;

#[cfg(target_arch = "x86_64")]
mod configuration;
#[cfg(target_arch = "x86_64")]
pub mod floating_pointer;
