use crate::Guid;

/// # References
/// * [EFI_SIGNATURE_LIST](https://uefi.org/specs/UEFI/2.11/32_Secure_Boot_and_Driver_Signing.html#efi-signature-data)
/// # TODO
/// * Add all fields.
#[derive(Debug)]
#[repr(C)]
pub struct List {
    typ: Guid,
}
