//! [ACPI Machine Language (AML) Specification](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#acpi-machine-language-aml-specification)

use alloc::vec::Vec;

/// # TermList
/// # References
/// * [TermList](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#termlist)
pub struct TermList(Vec<TermObj>);

/// # DefScope
/// # References
/// * [DefScope](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defscope)
struct DefScope(ScopeOp);

/// # NameSpaceModifierObj
/// # References
/// * [NameSpaceModifierObj](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#namespacemodifierobj)
enum NameSpaceModifierObj {
    DefScope(DefScope),
}

/// # Object
/// # References
/// * [Object](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#object)
enum Object {
    NameSpaceModifierObj(NameSpaceModifierObj),
}

/// # TermObj
/// # References
/// * [TermObj](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#termobj)
enum TermObj {
    Object(Object),
}

/// # ScopeOp
/// # References
/// * [ScopeOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#scopeop)
struct ScopeOp;
