pub mod apic_sapic;
pub mod x2apic;

#[io::register]
struct Flags {
    enabled: bool,
    __: [bool; 31],
}
