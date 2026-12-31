#[io::register]
pub struct Flags {
    enabled: bool,
    architectural_transactions: bool,
    __: [bool; 30],
}
