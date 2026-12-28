use {
    super::Type,
    core::fmt::{Debug, Formatter, Result},
};

/// # References
/// * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.3.1 Processor Entries
#[derive(packed::Accessor)]
#[repr(C, packed)]
pub struct Entry {
    entry: Type,
    local_apic_id: u8,
    local_apic_version: u8,
    cpu_flags: CpuFlagsRaw,
    cpu_signature: CpuSignatureRaw,
    feature_flags: FeatureFlagsRaw,
    reserved: u64,
}

impl Entry {
    fn get_cpu_flags(&self) -> CpuFlags {
        self.cpu_flags().into()
    }

    fn get_cpu_signature(&self) -> CpuSignature {
        self.cpu_signature().into()
    }

    fn get_feature_flags(&self) -> FeatureFlags {
        self.feature_flags().into()
    }
}

impl Debug for Entry {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_struct("Entry")
            .field("entry", &self.entry())
            .field("local_apic_id", &self.local_apic_id())
            .field("local_apic_version", &self.local_apic_version())
            .field("cpu_flags", &self.get_cpu_flags())
            .field("cpu_signature", &self.get_cpu_signature())
            .field("feature_flags", &self.get_feature_flags())
            .finish()
    }
}

impl super::Entry for Entry {
    const TYPE: Type = Type::Processor;

    fn get_type(&self) -> Type {
        self.entry()
    }
}

/// # References
/// * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.3.1 Processor Entries, Table 4-4. Processor Entry Fields
#[io::register]
struct CpuFlags {
    en: bool,
    bp: bool,
    __: [bool; 6],
}

/// # References
/// * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.3.1 Processor Entries, Table 4-4. Processor Entry Fields
#[io::register]
struct CpuSignature {
    stepping: [bool; 4],
    model: [bool; 4],
    family: [bool; 4],
    __: [bool; 20],
}

/// # References
/// * [MultiProcessor Specification](https://pdos.csail.mit.edu/6.828/2010/readings/ia32/MPspec.pdf) 4.3.1 Processor Entries, Table 4-6. Feature Flags from CPUID Instruction
#[io::register]
struct FeatureFlags {
    fpu: bool,
    __: [bool; 6],
    mce: bool,
    cx8: bool,
    apic: bool,
    __: [bool; 22],
}
