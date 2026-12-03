//! [ACPI Machine Language (AML) Specification](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#acpi-machine-language-aml-specification)

use {alloc::vec::Vec, language::Symbol};

/// # TermList
/// # References
/// * [TermList](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#termlist)
#[derive(Debug, Symbol)]
pub struct TermList(Vec<TermObj>);

impl From<&[u8]> for TermList {
    fn from(term_list: &[u8]) -> Self {
        Self::parse(term_list).unwrap().0
    }
}

/// # ByteData
/// # References
/// * [ByteData](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#bytedata)
#[derive(Debug, Symbol)]
#[value(..)]
struct ByteData(u8);

/// # DefScope
/// # References
/// * [DefScope](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defscope)
#[derive(Debug, Symbol)]
struct DefScope(ScopeOp);

/// # NameSpaceModifierObj
/// # References
/// * [NameSpaceModifierObj](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#namespacemodifierobj)
#[derive(Debug, Symbol)]
enum NameSpaceModifierObj {
    DefScope(DefScope),
}

/// # Object
/// # References
/// * [Object](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#object)
#[derive(Debug, Symbol)]
enum Object {
    NameSpaceModifierObj(NameSpaceModifierObj),
}

/// # PkgLeadByte
/// # References
/// * [PkgLeadByte](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#pkgleadbyte)
#[io::register]
struct PkgLeadByte {
    length: [bool; 6],
    byte_data_count: [bool; 2],
}

impl PkgLeadByte {
    fn parse(bytes: &[u8]) -> Option<(Self, &[u8])> {
        bytes
            .split_first()
            .map(|(byte, remaining_bytes)| (PkgLeadByteRaw(*byte).into(), remaining_bytes))
    }
}

/// # TermObj
/// # References
/// * [TermObj](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#termobj)
#[derive(Debug, Symbol)]
enum TermObj {
    Object(Object),
}

/// # ScopeOp
/// # References
/// * [ScopeOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#scopeop)
#[derive(Debug, Symbol)]
#[value(0x10)]
struct ScopeOp;
