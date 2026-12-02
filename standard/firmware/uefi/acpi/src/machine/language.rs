//! [ACPI Machine Language (AML) Specification](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#acpi-machine-language-aml-specification)

use {alloc::vec::Vec, language::Symbol};

/// # TermList
/// # References
/// * [TermList](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#termlist)
#[derive(Symbol)]
pub struct TermList(Vec<TermObj>);

/// # DefScope
/// # References
/// * [DefScope](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defscope)
#[derive(Symbol)]
struct DefScope(ScopeOp);

/// # NameSpaceModifierObj
/// # References
/// * [NameSpaceModifierObj](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#namespacemodifierobj)
#[derive(Symbol)]
enum NameSpaceModifierObj {
    DefScope(DefScope),
}

/// # Object
/// # References
/// * [Object](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#object)
#[derive(Symbol)]
enum Object {
    NameSpaceModifierObj(NameSpaceModifierObj),
}

/// # TermObj
/// # References
/// * [TermObj](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#termobj)
#[derive(Symbol)]
enum TermObj {
    Object(Object),
}

/// # ScopeOp
/// # References
/// * [ScopeOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#scopeop)
#[derive(Symbol)]
#[terminal = 0x10]
struct ScopeOp;
