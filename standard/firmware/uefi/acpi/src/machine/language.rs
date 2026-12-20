//! [ACPI Machine Language (AML) Specification](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#acpi-machine-language-aml-specification)

use {
    super::tree,
    alloc::{
        boxed::Box,
        string::{String, ToString},
        vec,
        vec::Vec,
    },
    core::{
        fmt::{Debug, Display, Formatter, Result},
        iter::once,
    },
    language::Symbol,
};

/// # References
/// * [AccessAttrib](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#accessattrib)
#[derive(Debug, Symbol)]
struct AccessAttrib(ByteData);

/// # References
/// * [AccessField](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#accessfield)
#[derive(Debug, Symbol)]
struct AccessField(AccessFieldOp, AccessType, AccessAttrib);

#[derive(Debug, Symbol)]
#[value(0x01)]
struct AccessFieldOp;

/// # References
/// * [AccessLength](https://github.com/open-acpica/acpica/blob/ebd83588a2a35e8194aead9539b5afd0008e16f5/source/components/parser/psargs.c#L759-L770)
#[derive(Debug, Symbol)]
struct AccessLength(ByteData);

/// # References
/// * [AccessType](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#accesstype)
#[derive(Debug, Symbol)]
struct AccessType(ByteData);

/// # References
/// * [AcquireOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#acquireop)
#[derive(Debug, Symbol)]
struct AcquireOp(ExtOpPrefix, AcquireOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x23)]
struct AcquireOpSuffix;

/// # References
/// * [AddOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#addop)
#[derive(Debug, Symbol)]
#[value(0x72)]
struct AddOp;

/// # References
/// * [AliasOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#aliasop)
#[derive(Debug, Symbol)]
#[value(0x06)]
struct AliasOp;

/// # References
/// * [AndOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#andop)
#[derive(Debug, Symbol)]
#[value(0x7b)]
struct AndOp;

/// # References
/// * [ArgObj](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#argobj)
#[derive(Debug, Symbol)]
#[value(0x68..=0x6e)]
struct ArgObj(u8);

/// # References
/// * [ArgObject](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#argobject)
#[derive(Debug, Symbol)]
struct ArgObject(TermArg);

/// # References
/// * [ArgumentCount](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#argumentcount)
#[derive(Debug, Symbol)]
struct ArgumentCount(ByteData);

impl From<&ArgumentCount> for usize {
    fn from(ArgumentCount(byte_data): &ArgumentCount) -> Self {
        let argument_count: u8 = byte_data.into();
        argument_count as Self
    }
}

/// # References
/// * [AsciiChar](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#asciichar)
#[derive(Symbol)]
#[value(0x01..=0x7f)]
struct AsciiChar(char);

impl From<&AsciiChar> for char {
    fn from(AsciiChar(ascii_char): &AsciiChar) -> Self {
        *ascii_char
    }
}

/// # References
/// * [AsciiCharList](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#asciicharlist)
#[derive(Symbol)]
struct AsciiCharList(Vec<AsciiChar>);

impl Display for AsciiCharList {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        write!(
            formatter,
            "{}",
            self.0.iter().map(Into::<char>::into).collect::<String>()
        )
    }
}

/// # References
/// * [BankFieldOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#bankfieldop)
#[derive(Debug, Symbol)]
struct BankFieldOp(ExtOpPrefix, BankFieldOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x87)]
struct BankFieldOpSuffix;

/// # References
/// * [BankValue](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#bankvalue)
#[derive(Debug, Symbol)]
struct BankValue(TermArg);

/// # References
/// * [BcdValue](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#bcdvalue)
#[derive(Debug, Symbol)]
struct BcdValue(TermArg);

/// # References
/// * [BitIndex](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#bitindex)
#[derive(Debug, Symbol)]
struct BitIndex(TermArg);

/// # References
/// * [BreakOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#breakop)
#[derive(Debug, Symbol)]
#[value(0xa5)]
struct BreakOp;

/// # References
/// * [BreakPointOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#breakpointop)
#[derive(Debug, Symbol)]
#[value(0xcc)]
struct BreakPointOp;

/// # References
/// * [BufData](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#bufdata)
#[derive(Debug, Symbol)]
struct BufData(TermArg);

/// # References
/// * [BuffPkgStrObj](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#buffpkgstrobj)
#[derive(Debug, Symbol)]
struct BuffPkgStrObj(TermArg);

/// # References
/// * [BufferOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#bufferop)
/// * [AML_BUFFER_OP](https://github.com/open-acpica/acpica/blob/master/source/include/amlcode.h#L31)
#[derive(Debug, Symbol)]
#[value(0x11)]
struct BufferOp;

/// # References
/// * [BufferSize](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#buffersize)
#[derive(Debug, Symbol)]
struct BufferSize(TermArg);

/// # References
/// * [ByteConst](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#byteconst)
#[derive(Symbol)]
struct ByteConst(BytePrefix, ByteData);

impl Debug for ByteConst {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        write!(formatter, "{:#04x?}", Into::<u8>::into(self))
    }
}

impl From<&ByteConst> for u8 {
    fn from(ByteConst(_, byte_data): &ByteConst) -> Self {
        byte_data.into()
    }
}

/// # References
/// * [ByteData](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#bytedata)
#[derive(Clone, Symbol)]
#[value(..)]
struct ByteData(u8);

impl Debug for ByteData {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        write!(formatter, "{:#04x?}", Into::<u8>::into(self))
    }
}

impl From<&ByteData> for u8 {
    fn from(ByteData(byte_data): &ByteData) -> Self {
        *byte_data
    }
}

/// # References
/// * [ByteIndex](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#byteindex)
#[derive(Debug, Symbol)]
struct ByteIndex(TermArg);

/// # References
/// * [ByteList](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#bytelist)
#[derive(Clone, Debug, Symbol)]
struct ByteList(Vec<ByteData>);

impl From<&ByteList> for Vec<u8> {
    fn from(ByteList(byte_list): &ByteList) -> Self {
        byte_list.iter().map(Into::into).collect()
    }
}

/// # References
/// * [BytePrefix](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#byteprefix)
#[derive(Debug, Symbol)]
#[value(0x0a)]
struct BytePrefix;

/// # References
/// * [ComputationalData](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#computationaldata)
#[derive(Debug, Symbol)]
enum ComputationalData {
    ByteConst(ByteConst),
    WordConst(WordConst),
    DWordConst(DWordConst),
    QWordConst(QWordConst),
    Str(Str),
    ConstObj(ConstObj),
    RevisionOp(RevisionOp),
    DefBuffer(DefBuffer),
}

/// # References
/// * [ConcatOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#concatop)
#[derive(Debug, Symbol)]
#[value(0x73)]
struct ConcatOp;

/// # References
/// * [ConcatResOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#concatresop)
#[derive(Debug, Symbol)]
#[value(0x84)]
struct ConcatResOp;

/// # References
/// * [CondRefOfOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#condrefofop)
#[derive(Debug, Symbol)]
struct CondRefOfOp(ExtOpPrefix, CondRefOfOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x12)]
struct CondRefOfOpSuffix;

/// # References
/// * [ConnectField](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#connectfield)
/// * [ACPICA parser](https://github.com/open-acpica/acpica/blob/ebd83588a2a35e8194aead9539b5afd0008e16f5/source/components/parser/psargs.c#L774-L864)
#[derive(Debug, Symbol)]
struct ConnectField(ConnectFieldOp, ConnectFieldEnum);

#[derive(Debug, Symbol)]
enum ConnectFieldEnum {
    /// * [ACPICA parser](https://github.com/open-acpica/acpica/blob/master/source/components/parser/psargs.c#L849-L858)
    NameString(NameString),
    /// * [ACPICA parser](https://github.com/open-acpica/acpica/blob/master/source/components/parser/psargs.c#L783-L845)
    BufferData(DefBuffer),
}

/// # References
/// * [AML_FIELD_CONNECTION_OP](https://github.com/open-acpica/acpica/blob/ebd83588a2a35e8194aead9539b5afd0008e16f5/source/include/amlcode.h#L166)
/// * [case AML_FIELD_CONNECTION_OP](https://github.com/open-acpica/acpica/blob/master/source/components/parser/psargs.c#L658-L662)
/// * [AML_INT_CONNECTION_OP](https://github.com/open-acpica/acpica/blob/master/source/include/amlcode.h#L183)
#[derive(Debug, Symbol)]
#[value(0x02)]
struct ConnectFieldOp;

/// # References
/// * [ConstObj](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#constobj)
#[derive(Debug, Symbol)]
enum ConstObj {
    Zero(ZeroOp),
    One(OneOp),
    Ones(OnesOp),
}

/// # References
/// * [ContinueOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#continueop)
#[derive(Debug, Symbol)]
#[value(0x9f)]
struct ContinueOp;

/// # References
/// * [CopyObjectOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#copyobjectop)
#[derive(Debug, Symbol)]
#[value(0x9d)]
struct CopyObjectOp;

/// # References
/// * [CreateBitFieldOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#createbitfieldop)
#[derive(Debug, Symbol)]
#[value(0x8d)]
struct CreateBitFieldOp;

/// # References
/// * [CreateByteFieldOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#createbytefieldop)
#[derive(Debug, Symbol)]
#[value(0x8c)]
struct CreateByteFieldOp;

/// # References
/// * [CreateDWordFieldOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#createdwordfieldop)
#[derive(Debug, Symbol)]
#[value(0x8a)]
struct CreateDWordFieldOp;

/// # References
/// * [CreateFieldOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#createfieldop)
#[derive(Debug, Symbol)]
#[value(0x13)]
struct CreateFieldOp;

/// # References
/// * [CreateQWordFieldOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#createqwordfieldop)
#[derive(Debug, Symbol)]
#[value(0x8f)]
struct CreateQWordFieldOp;

/// # References
/// * [CreateWordFieldOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#createwordfieldop)
#[derive(Debug, Symbol)]
#[value(0x8b)]
struct CreateWordFieldOp;

/// # References
/// * [DWordConst](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#dwordconst)
#[derive(Symbol)]
struct DWordConst(DWordPrefix, DWordData);

impl Debug for DWordConst {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        write!(formatter, "{:#010x?}", Into::<u32>::into(self))
    }
}

impl From<&DWordConst> for u32 {
    fn from(DWordConst(_, dword_data): &DWordConst) -> Self {
        dword_data.into()
    }
}

/// # References
/// * [DWordData](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#dworddata)
#[derive(Symbol)]
struct DWordData([WordData; 2]);

impl Debug for DWordData {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        write!(formatter, "{:#010x?}", Into::<u32>::into(self))
    }
}

impl From<&DWordData> for u32 {
    fn from(DWordData(word_data): &DWordData) -> Self {
        word_data
            .iter()
            .map(Into::<u16>::into)
            .fold(0, |dword_data, word_data| {
                (dword_data << u16::BITS) + word_data as Self
            })
    }
}

/// # References
/// * [DWordPrefix](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#dwordprefix)
#[derive(Debug, Symbol)]
#[value(0x0c)]
struct DWordPrefix;

/// # References
/// * [Data](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#data)
#[derive(Debug, Symbol)]
struct Data(TermArg);

/// # References
/// * [DataObject](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#dataobject)
#[derive(Debug, Symbol)]
enum DataObject {
    ComputationalData(ComputationalData),
    DefPackage(DefPackage),
    DefVarPackage(DefVarPackage),
}

/// # References
/// * [DataRefObject](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#datarefobject)
#[derive(Debug, Symbol)]
enum DataRefObject {
    DataObject(DataObject),
    ObjReference(ObjReference),
}

/// # References
/// * [DataRegionOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#dataregionop)
#[derive(Debug, Symbol)]
struct DataRegionOp(ExtOpPrefix, DataRegionOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x88)]
struct DataRegionOpSuffix;

/// # References
/// * [DebugObj](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#debugobj)
#[derive(Debug, Symbol)]
struct DebugObj(DebugOp);

/// # References
/// * [DebugOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#debugop)
#[derive(Debug, Symbol)]
struct DebugOp(ExtOpPrefix, DebugOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x31)]
struct DebugOpSuffix;

/// # References
/// * [DecrementOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#decrementop)
#[derive(Debug, Symbol)]
#[value(0x76)]
struct DecrementOp;

/// # References
/// * [DefAcquire](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defacquire)
#[derive(Debug, Symbol)]
struct DefAcquire(AcquireOp, MutexObject, Timeout);

/// # References
/// * [DefAdd](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defadd)
#[derive(Debug, Symbol)]
struct DefAdd(AddOp, [Operand; 2], Target);

/// # References
/// * [DefAlias](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defalias)
/// The first NameString is an old name.
/// The second NameString is a new name.
#[derive(Debug, Symbol)]
#[has_original_path]
struct DefAlias(AliasOp, [NameString; 2]);

impl DefAlias {
    fn original_path(&self) -> tree::Path {
        let Self(_, [original_path, _]) = self;
        original_path.into()
    }
}

/// # References
/// * [DefAnd](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defand)
#[derive(Debug, Symbol)]
struct DefAnd(AndOp, [Operand; 2], Target);

/// # References
/// * [DefBankField](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defbankfield)
/// The first NameString points at an DefOpRegion that there is the bank field on.
/// The second NameString points the bank switch register.
/// DefBankField doesn't have its own name and fields in the FieldList are referenced directly.
#[derive(Debug, Symbol)]
struct DefBankField(
    BankFieldOp,
    PkgLength,
    [NameString; 2],
    BankValue,
    FieldFlags,
    FieldList,
);

/// # References
/// * [DefBreak](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defbreak)
#[derive(Debug, Symbol)]
struct DefBreak(BreakOp);

/// # References
/// * [DefBreakPoint](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defbreakpoint)
#[derive(Debug, Symbol)]
struct DefBreakPoint(BreakPointOp);

/// # References
/// * [DefBuffer](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defbuffer)
#[derive(Debug, Symbol)]
struct DefBuffer(BufferOp, PkgLength, BufferSize, ByteList);

/// # References
/// * [DefConcat](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defconcat)
#[derive(Debug, Symbol)]
struct DefConcat(ConcatOp, [Data; 2], Target);

/// # References
/// * [DefConcatRes](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defconcatres)
#[derive(Debug, Symbol)]
struct DefConcatRes(ConcatResOp, [BufData; 2], Target);

/// # References
/// * [DefCondRefOf](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defcondrefof)
#[derive(Debug, Symbol)]
struct DefCondRefOf(CondRefOfOp, SuperName, Target);

/// # References
/// * [DefContinue](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defcontinue)
#[derive(Debug, Symbol)]
struct DefContinue(ContinueOp);

/// # References
/// * [DefCopyObject](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defcopyobject)
#[derive(Debug, Symbol)]
struct DefCopyObject(CopyObjectOp, TermArg, SimpleName);

/// # References
/// * [DefCreateBitField](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defcreatebitfield)
#[derive(Debug, Symbol)]
struct DefCreateBitField(CreateBitFieldOp, SourceBuff, BitIndex, NameString);

/// # References
/// * [DefCreateByteField](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defcreatebytefield)
#[derive(Debug, Symbol)]
struct DefCreateByteField(CreateByteFieldOp, SourceBuff, ByteIndex, NameString);

/// # References
/// * [DefCreateDWordField](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defcreatedwordfield)
#[derive(Debug, Symbol)]
struct DefCreateDWordField(CreateDWordFieldOp, SourceBuff, ByteIndex, NameString);

/// # References
/// * [DefCreateField](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defcreatefield)
#[derive(Debug, Symbol)]
struct DefCreateField(CreateFieldOp, SourceBuff, BitIndex, NumBits, NameString);

/// # References
/// * [DefCreateQWordField](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defcreateqwordfield)
#[derive(Debug, Symbol)]
struct DefCreateQWordField(CreateQWordFieldOp, SourceBuff, ByteIndex, NameString);

/// # References
/// * [DefCreateWordField](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defcreatewordfield)
#[derive(Debug, Symbol)]
struct DefCreateWordField(CreateWordFieldOp, SourceBuff, ByteIndex, NameString);

/// # References
/// * [DefDataRegion](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defdataregion)
#[derive(Debug, Symbol)]
struct DefDataRegion(DataRegionOp, NameString, [TermArg; 3]);

/// # References
/// * [DefDecrement](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defdecrement)
#[derive(Debug, Symbol)]
struct DefDecrement(DecrementOp, SuperName);

/// # References
/// * [DefDerefOf](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defderefof)
#[derive(Debug, Symbol)]
struct DefDerefOf(DerefOfOp, ObjReference);

/// # References
/// * [DefDevice](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defdevice)
#[derive(Debug, Symbol)]
struct DefDevice(DeviceOp, PkgLength, NameString, TermList);

/// # References
/// * [DefDivide](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defdivide)
#[derive(Debug, Symbol)]
struct DefDivide(DivideOp, Dividend, Divisor, Remainder, Quotient);

/// # References
/// * [DefElse](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defelse)
#[derive(Debug, Symbol)]
struct DefElse(ElseOp, PkgLength, TermList);

/// # References
/// * [DefEvent](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defevent)
#[derive(Debug, Symbol)]
struct DefEvent(EventOp, NameString);

/// # References
/// * [DefExternal](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defexternal)
#[derive(Debug, Symbol)]
#[has_arguments]
struct DefExternal(ExternalOp, NameString, ObjectType, ArgumentCount);

impl DefExternal {
    fn number_of_arguments(&self) -> usize {
        let Self(.., argument_count) = self;
        argument_count.into()
    }
}

/// # References
/// * [DefFatal](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#deffatal)
#[derive(Debug, Symbol)]
struct DefFatal(FatalOp, FatalType, FatalCode, FatalArg);

/// # References
/// * [DefField](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#deffield)
#[derive(Debug, Symbol)]
struct DefField(FieldOp, PkgLength, NameString, FieldFlags, FieldList);

/// # References
/// * [DefFindSetLeftBit](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#deffindsetleftbit)
#[derive(Debug, Symbol)]
struct DefFindSetLeftBit(FindSetLeftBitOp, Operand, Target);

/// # References
/// * [DefFindSetRightBit](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#deffindsetrightbit)
#[derive(Debug, Symbol)]
struct DefFindSetRightBit(FindSetRightBitOp, Operand, Target);

/// # References
/// * [DefFromBcd](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#deffrombcd)
#[derive(Debug, Symbol)]
struct DefFromBcd(FromBcdOp, BcdValue, Target);

#[derive(Debug, Symbol)]
struct DefIf(IfOp, PkgLength, Predicate, TermList);

/// # References
/// * [DefIfElse](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defifelse)
#[derive(Debug, Symbol)]
struct DefIfElse(DefIf, Option<DefElse>);

/// # References
/// * [DefIncrement](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defincrement)
#[derive(Debug, Symbol)]
struct DefIncrement(IncrementOp, SuperName);

/// # References
/// * [DefIndex](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defindex)
#[derive(Debug, Symbol)]
struct DefIndex(IndexOp, BuffPkgStrObj, IndexValue, Target);

/// # References
/// * [DefIndexField](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defindexfield)
/// The first NameString points at the index register.
/// The second NemeString points at the data register.
/// DefIndexField doesn't have its own name and fields in the FieldList are referenced directly.
#[derive(Debug, Symbol)]
struct DefIndexField(
    IndexFieldOp,
    PkgLength,
    [NameString; 2],
    FieldFlags,
    FieldList,
);

/// # References
/// * [DefLAnd](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defland)
#[derive(Debug, Symbol)]
struct DefLAnd(LAndOp, [Operand; 2]);

/// # References
/// * [DefLEqual](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#deflequal)
#[derive(Debug, Symbol)]
struct DefLEqual(LEqualOp, [Operand; 2]);

/// # References
/// * [DefLGreater](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#deflgreater)
#[derive(Debug, Symbol)]
struct DefLGreater(LGreaterOp, [Operand; 2]);

/// # References
/// * [DefLLess](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#deflless)
#[derive(Debug, Symbol)]
struct DefLLess(LLessOp, [Operand; 2]);

/// # References
/// * [DefLNot](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#deflnot)
#[derive(Debug, Symbol)]
struct DefLNot(LNotOp, Operand);

/// # References
/// * [DefLOr](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#deflor)
#[derive(Debug, Symbol)]
struct DefLOr(LOrOp, [Operand; 2]);

/// # References
/// * [DefLoad](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defload)
#[derive(Debug, Symbol)]
struct DefLoad(LoadOp, NameString, Target);

/// # References
/// * [DefLoadTable](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defloadtable)
#[derive(Debug, Symbol)]
struct DefLoadTable(LoadTableOp, [TermArg; 6]);

/// # References
/// * [DefMatch](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defmatch)
#[derive(Debug, Symbol)]
struct DefMatch(MatchOp, SearchPkg, [(MatchOpcode, Operand); 2], StartIndex);

/// # References
/// * [DefMethod](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defmethod)
#[derive(Debug, Symbol)]
#[has_arguments]
struct DefMethod(MethodOp, PkgLength, NameString, MethodFlags, Procedure);

impl DefMethod {
    fn number_of_arguments(&self) -> usize {
        let Self(.., method_flags, _) = self;
        method_flags.number_of_arguments()
    }
}

/// # References
/// * [DefMid](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defmid)
#[derive(Debug, Symbol)]
struct DefMid(MidOp, MidObj, [TermArg; 2], Target);

/// # References
/// * [DefMod](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defmod)
#[derive(Debug, Symbol)]
struct DefMod(ModOp, Dividend, Divisor, Target);

/// # References
/// * [DefMultiply](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defmultiply)
#[derive(Debug, Symbol)]
struct DefMultiply(MultiplyOp, [Operand; 2], Target);

/// # References
/// * [DefMutex](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defmutex)
#[derive(Debug, Symbol)]
struct DefMutex(MutexOp, NameString, SyncFlags);

/// # References
/// * [DefNAnd](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defnand)
#[derive(Debug, Symbol)]
struct DefNAnd(NAndOp, [Operand; 2], Target);

/// # References
/// * [DefNOr](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defnor)
#[derive(Debug, Symbol)]
struct DefNOr(NOrOp, [Operand; 2], Target);

/// # References
/// * [DefName](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defname)
#[derive(Debug, Symbol)]
struct DefName(NameOp, NameString, DataRefObject);

/// # References
/// * [DefNoop](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defnoop)
#[derive(Debug, Symbol)]
struct DefNoop(NoopOp);

/// # References
/// * [DefNot](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defnot)
#[derive(Debug, Symbol)]
struct DefNot(NotOp, Operand, Target);

/// # References
/// * [DefNotify](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defnotify)
#[derive(Debug, Symbol)]
struct DefNotify(NotifyOp, NotifyObject, NotifyValue);

/// # References
/// * [DefObjectType](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defobjecttype)
#[derive(Debug, Symbol)]
struct DefObjectType(ObjectTypeOp, DefObjectTypeEnum);

#[derive(Debug, Symbol)]
enum DefObjectTypeEnum {
    SimpleName(SimpleName),
    DebugObj(DebugObj),
    DefRefOf(DefRefOf),
    DefDerefOf(DefDerefOf),
    DefIndex(DefIndex),
}

/// # References
/// * [DefOpRegion](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defopregion)
#[derive(Debug, Symbol)]
struct DefOpRegion(OpRegionOp, NameString, RegionSpace, RegionOffset, RegionLen);

/// # References
/// * [DefOr](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defor)
#[derive(Debug, Symbol)]
struct DefOr(OrOp, [Operand; 2], Target);

/// # References
/// * [DefPackage](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defpackage)
#[derive(Debug, Symbol)]
struct DefPackage(PackageOp, PkgLength, NumElements, PackageElementList);

/// # References
/// * [DefPowerRes](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defpowerres)
#[derive(Debug, Symbol)]
struct DefPowerRes(
    PowerResOp,
    PkgLength,
    NameString,
    SystemLevel,
    ResourceOrder,
    TermList,
);

/// # References
/// * [Advanced Configuration and Power Interface Specification](https://uefi.org/sites/default/files/resources/ACPI_5_1release.pdf) 20.2.5.2 Named Objects Encoding
#[derive(Debug, Symbol)]
struct DefProcessor(
    ProcessorOp,
    PkgLength,
    NameString,
    ProcId,
    PblkAddr,
    PblkLen,
    ObjectList,
);

/// # References
/// * [DefRefOf](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defrefof)
#[derive(Debug, Symbol)]
struct DefRefOf(RefOfOp, SuperName);

/// # References
/// * [DefRelease](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defrelease)
#[derive(Debug, Symbol)]
struct DefRelease(ReleaseOp, MutexObject);

/// # References
/// * [DefReset](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defreset)
#[derive(Debug, Symbol)]
struct DefReset(ResetOp, EventObject);

/// # References
/// * [DefReturn](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defreturn)
#[derive(Debug, Symbol)]
struct DefReturn(ReturnOp, ArgObject);

/// # References
/// * [DefScope](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defscope)
#[derive(Debug, Symbol)]
struct DefScope(ScopeOp, PkgLength, NameString, TermList);

/// # References
/// * [DefShiftLeft](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defshiftleft)
#[derive(Debug, Symbol)]
struct DefShiftLeft(ShiftLeftOp, Operand, ShiftCount, Target);

/// # References
/// * [DefShiftRight](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defshiftright)
#[derive(Debug, Symbol)]
struct DefShiftRight(ShiftRightOp, Operand, ShiftCount, Target);

/// # References
/// * [DefSignal](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defsignal)
#[derive(Debug, Symbol)]
struct DefSignal(SignalOp, EventObject);

/// # References
/// * [DefSizeOf](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defsizeof)
#[derive(Debug, Symbol)]
struct DefSizeOf(SizeOfOp, SuperName);

/// # References
/// * [DefSleep](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defsleep)
#[derive(Debug, Symbol)]
struct DefSleep(SleepOp, MsecTime);

/// # References
/// * [DefStall](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defstall)
#[derive(Debug, Symbol)]
struct DefStall(StallOp, UsecTime);

/// # References
/// * [DefStore](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defstore)
#[derive(Debug, Symbol)]
struct DefStore(StoreOp, TermArg, SuperName);

/// # References
/// * [DefSubtract](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defsubtract)
#[derive(Debug, Symbol)]
struct DefSubtract(SubtractOp, [Operand; 2], Target);

/// # References
/// * [DefThermalZone](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defthermalzone)
#[derive(Debug, Symbol)]
struct DefThermalZone(ThermalZoneOp, PkgLength, NameString, TermList);

/// # References
/// * [DefTimer](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#deftimer)
#[derive(Debug, Symbol)]
struct DefTimer(TimerOp);

/// # References
/// * [DefToBcd](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#deftobcd)
#[derive(Debug, Symbol)]
struct DefToBcd(ToBcdOp, Operand, Target);

/// # References
/// * [DefToBuffer](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#deftobuffer)
#[derive(Debug, Symbol)]
struct DefToBuffer(ToBufferOp, Operand, Target);

/// # References
/// * [DefToDecimalString](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#deftodecimalstring)
#[derive(Debug, Symbol)]
struct DefToDecimalString(ToDecimalStringOp, Operand, Target);

/// # References
/// * [DefToHexString](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#deftohexstring)
#[derive(Debug, Symbol)]
struct DefToHexString(ToHexStringOp, Operand, Target);

/// # References
/// * [DefToInteger](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#deftointeger)
#[derive(Debug, Symbol)]
struct DefToInteger(ToIntegerOp, Operand, Target);

/// # References
/// * [DefToString](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#deftostring)
#[derive(Debug, Symbol)]
struct DefToString(ToStringOp, TermArg, LengthArg, Target);

/// # References
/// * [DefVarPackage](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defvarpackage)
#[derive(Debug, Symbol)]
struct DefVarPackage(VarPackageOp, PkgLength, VarNumElements, PackageElementList);

/// # References
/// * [DefWait](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defwait)
#[derive(Debug, Symbol)]
struct DefWait(WaitOp, EventObject, Operand);

/// # References
/// * [DefWhile](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defwhile)
#[derive(Debug, Symbol)]
struct DefWhile(WhileOp, PkgLength, Predicate, TermList);

/// # References
/// * [DefXOr](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#defxor)
#[derive(Debug, Symbol)]
struct DefXOr(XOrOp, [Operand; 2], Target);

/// # References
/// * [DerefOfOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#derefofop)
#[derive(Debug, Symbol)]
#[value(0x83)]
struct DerefOfOp;

/// # References
/// * [DeviceOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#deviceop)
#[derive(Debug, Symbol)]
struct DeviceOp(ExtOpPrefix, DeviceOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x82)]
struct DeviceOpSuffix;

/// # References
/// * [DigitChar](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#digitchar)
#[derive(Clone, Debug, Symbol)]
#[value('0'..='9')]
struct DigitChar(char);

impl From<&DigitChar> for char {
    fn from(DigitChar(digit_char): &DigitChar) -> Self {
        *digit_char
    }
}

/// # References
/// * [DivideOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#divideop)
#[derive(Debug, Symbol)]
#[value(0x78)]
struct DivideOp;

/// # References
/// * [Dividend](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#dividend)
#[derive(Debug, Symbol)]
struct Dividend(TermArg);

/// # References
/// * [Divisor](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#divisor)
#[derive(Debug, Symbol)]
struct Divisor(TermArg);

/// # References
/// * [DualNamePath](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#dualnamepath)
#[derive(Clone, Symbol)]
struct DualNamePath(DualNamePrefix, [NameSeg; 2]);

/// # References
/// * [DualNamePrefix](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#dualnameprefix)
#[derive(Clone, Debug, Symbol)]
#[value(0x2e)]
struct DualNamePrefix;

/// # References
/// * [ElseOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#elseop)
#[derive(Debug, Symbol)]
#[value(0xa1)]
struct ElseOp;

/// # References
/// * [EventObject](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#eventobject)
#[derive(Debug, Symbol)]
struct EventObject(SuperName);

/// # References
/// * [EventOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#eventop)
#[derive(Debug, Symbol)]
struct EventOp(ExtOpPrefix, EventOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x02)]
struct EventOpSuffix;

/// # References
/// * [ExpressionOpcode](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#expressionopcode)
#[derive(Debug, Symbol)]
enum ExpressionOpcode {
    Acquire(DefAcquire),
    Add(DefAdd),
    And(DefAnd),
    Buffer(DefBuffer),
    Concat(DefConcat),
    ConcatRes(DefConcatRes),
    CondRefOf(DefCondRefOf),
    CopyObject(DefCopyObject),
    Decrement(DefDecrement),
    DerefOf(DefDerefOf),
    Divide(DefDivide),
    FindSetLeftBit(DefFindSetLeftBit),
    FindSetRightBit(DefFindSetRightBit),
    FromBcd(DefFromBcd),
    Increment(DefIncrement),
    Index(DefIndex),
    LAnd(DefLAnd),
    LEqual(DefLEqual),
    LGreater(DefLGreater),
    LLess(DefLLess),
    Mid(DefMid),
    LNot(DefLNot),
    LoadTable(DefLoadTable),
    LOr(DefLOr),
    Match(DefMatch),
    Mod(DefMod),
    Multiply(DefMultiply),
    NAnd(DefNAnd),
    NOr(DefNOr),
    Not(DefNot),
    ObjectType(DefObjectType),
    Or(DefOr),
    Package(DefPackage),
    VarPackage(DefVarPackage),
    RefOf(DefRefOf),
    ShiftLeft(DefShiftLeft),
    ShiftRight(DefShiftRight),
    SizeOf(DefSizeOf),
    Store(DefStore),
    Subtract(DefSubtract),
    Timer(DefTimer),
    ToBcd(DefToBcd),
    ToBuffer(DefToBuffer),
    ToDecimalString(DefToDecimalString),
    ToHexString(DefToHexString),
    ToInteger(DefToInteger),
    ToString(DefToString),
    Wait(DefWait),
    XOr(DefXOr),
    MethodInvocation(MethodInvocation),
}

/// # References
/// * [ExtOpPrefix](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#extopprefix)
#[derive(Debug, Symbol)]
#[value(0x5b)]
struct ExtOpPrefix;

/// # References
/// * [ExtendedAccessAttrib](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#extendedaccessattrib)
#[derive(Debug, Symbol)]
struct ExtendedAccessAttrib(ByteData);

/// # References
/// * [ExtendedAccessField](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#extendedaccessfield)
#[derive(Debug, Symbol)]
struct ExtendedAccessField(
    ExtendedAccessFieldOp,
    AccessType,
    ExtendedAccessAttrib,
    AccessLength,
);

/// # References
/// * [AML_FIELD_EXT_ACCESS_OP](https://github.com/open-acpica/acpica/blob/ebd83588a2a35e8194aead9539b5afd0008e16f5/source/include/amlcode.h#L167)
/// * [case AML_FIELD_EXT_ACCESS_OP](https://github.com/open-acpica/acpica/blob/ebd83588a2a35e8194aead9539b5afd0008e16f5/source/components/parser/psargs.c#L664-L668)
/// * [AML_INT_EXTACCESSFIELD_OP](https://github.com/open-acpica/acpica/blob/ebd83588a2a35e8194aead9539b5afd0008e16f5/source/include/amlcode.h#L184)
#[derive(Debug, Symbol)]
#[value(0x03)]
struct ExtendedAccessFieldOp;

/// # References
/// * [ExternalOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#externalop)
#[derive(Debug, Symbol)]
#[value(0x15)]
struct ExternalOp;

/// # References
/// * [FatalArg](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#fatalarg)
#[derive(Debug, Symbol)]
struct FatalArg(TermArg);

/// # References
/// * [FatalCode](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#fatalcode)
#[derive(Debug, Symbol)]
struct FatalCode(DWordData);

/// # References
/// * [FatalOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#fatalop)
#[derive(Debug, Symbol)]
struct FatalOp(ExtOpPrefix, FatalOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x32)]
struct FatalOpSuffix;

/// # References
/// * [FatalType](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#fataltype)
#[derive(Debug, Symbol)]
struct FatalType(ByteData);

/// # References
/// * [FieldElement](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#fieldelement)
#[derive(Debug, Symbol)]
enum FieldElement {
    Named(NamedField),
    Reserved(ReservedField),
    Access(AccessField),
    ExtendedAccess(ExtendedAccessField),
    Connect(ConnectField),
}

/// # References
/// * [FieldFlags](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#fieldflags)
#[io::register]
struct FieldFlags {
    access_type: [bool; 4],
    lock_rule: bool,
    update_rule: [bool; 2],
    __: bool,
}

impl FieldFlags {
    fn grow_tree(&self, _: &mut tree::Node, _: &tree::Path) {}

    fn parse_detail(&mut self, _: &mut tree::Node, _: &tree::Path) {}

    fn parse_overview(bytes: &[u8], _: bool) -> Option<(Self, &[u8])> {
        bytes
            .split_first()
            .map(|(byte, remaining_bytes)| (FieldFlagsRaw(*byte).into(), remaining_bytes))
    }

    fn parse_procedure<'a>(
        bytes: &'a [u8],
        _: bool,
        _: &mut tree::Node,
        _: &tree::Path,
    ) -> Option<(Self, &'a [u8])> {
        Self::parse_overview(bytes, false)
    }
}

struct FieldLength(PkgLeadByte, Vec<ByteData>);

impl FieldLength {
    fn grow_tree(&self, _: &mut tree::Node, _: &tree::Path) {}

    fn my_length(&self) -> usize {
        let Self(_, option_bytes) = self;
        1 + option_bytes.len()
    }

    fn field_length(&self) -> usize {
        let Self(pkg_lead_byte, lengths) = self;
        (lengths
            .iter()
            .rev()
            .map(|ByteData(byte)| *byte as usize)
            .fold(0, |length, byte| (length << u8::BITS) + byte)
            << 4)
            + pkg_lead_byte.read_length_shift() as usize
    }

    fn parse_detail(&mut self, _: &mut tree::Node, _: &tree::Path) {}

    fn parse_overview(bytes: &[u8], _: bool) -> Option<(Self, &[u8])> {
        let (pkg_lead_byte, mut remaining_bytes): (PkgLeadByte, &[u8]) =
            PkgLeadByte::parse_overview(bytes, false).unwrap();
        let mut lengths: Vec<ByteData> = Vec::default();
        for _ in 0..pkg_lead_byte.byte_data_count() {
            let (length, bytes) = ByteData::parse_overview(remaining_bytes, false).unwrap();
            lengths.push(length);
            remaining_bytes = bytes;
        }
        Some((Self(pkg_lead_byte, lengths), remaining_bytes))
    }

    fn parse_procedure<'a>(
        bytes: &'a [u8],
        _: bool,
        _: &mut tree::Node,
        _: &tree::Path,
    ) -> Option<(Self, &'a [u8])> {
        Self::parse_overview(bytes, false)
    }
}

impl Debug for FieldLength {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_tuple("FieldLength")
            .field(&self.field_length())
            .finish()
    }
}

/// # References
/// * [FieldList](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#fieldlist)
#[derive(Debug, Symbol)]
struct FieldList(Vec<FieldElement>);

/// # References
/// * [FieldOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#fieldop)
#[derive(Debug, Symbol)]
struct FieldOp(ExtOpPrefix, FieldOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x81)]
struct FieldOpSuffix;

/// # References
/// * [FindSetLeftBitOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#findsetleftbitop)
#[derive(Debug, Symbol)]
#[value(0x81)]
struct FindSetLeftBitOp;

/// # References
/// * [FindSetRightBitOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#findsetrightbitop)
#[derive(Debug, Symbol)]
#[value(0x82)]
struct FindSetRightBitOp;

/// # References
/// * [FromBcdOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#frombcdop)
#[derive(Debug, Symbol)]
struct FromBcdOp(ExtOpPrefix, FromBcdOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x28)]
struct FromBcdOpSuffix;

/// # References
/// * [IfOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#ifop)
#[derive(Debug, Symbol)]
#[value(0xa0)]
struct IfOp;

/// # References
/// * [IncrementOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#incrementop)
#[derive(Debug, Symbol)]
#[value(0x75)]
struct IncrementOp;

/// # References
/// * [IndexFieldOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#indexfieldop)
#[derive(Debug, Symbol)]
struct IndexFieldOp(ExtOpPrefix, IndexFieldSuffix);

#[derive(Debug, Symbol)]
#[value(0x86)]
struct IndexFieldSuffix;

/// # References
/// * [IndexOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#indexop)
#[derive(Debug, Symbol)]
#[value(0x88)]
struct IndexOp;

/// # References
/// * [IndexValue](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#indexvalue)
#[derive(Debug, Symbol)]
struct IndexValue(TermArg);

/// # References
/// * [LAndOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#landop)
#[derive(Debug, Symbol)]
#[value(0x90)]
struct LAndOp;

/// # References
/// * [LEqualOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#lequalop)
#[derive(Debug, Symbol)]
#[value(0x93)]
struct LEqualOp;

/// # References
/// * [LGreaterOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#lgreaterop)
#[derive(Debug, Symbol)]
#[value(0x94)]
struct LGreaterOp;

/// # References
/// * [LLessOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#llessop)
#[derive(Debug, Symbol)]
#[value(0x95)]
struct LLessOp;

/// # References
/// * [LNotOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#lnotop)
#[derive(Debug, Symbol)]
#[value(0x92)]
struct LNotOp;

/// # References
/// * [LOrOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#lorop)
#[derive(Debug, Symbol)]
#[value(0x91)]
struct LOrOp;

/// # References
/// * [LeadNameChar](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#leadnamechar)
#[derive(Clone, Debug, Symbol)]
enum LeadNameChar {
    Uppercase(Uppercase),
    Underscore(Underscore),
}

impl From<&LeadNameChar> for char {
    fn from(lead_name_char: &LeadNameChar) -> Self {
        match lead_name_char {
            LeadNameChar::Uppercase(uppercase) => uppercase.into(),
            LeadNameChar::Underscore(underscore) => underscore.into(),
        }
    }
}

/// # References
/// * [LengthArg](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#lengtharg)
#[derive(Debug, Symbol)]
struct LengthArg(TermArg);

/// # References
/// * [LoadOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#loadop)
#[derive(Debug, Symbol)]
struct LoadOp(ExtOpPrefix, LoadOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x20)]
struct LoadOpSuffix;

/// # References
/// * [LoadTableOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#loadtableop)
#[derive(Debug, Symbol)]
struct LoadTableOp(ExtOpPrefix, LoadTableOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x1f)]
struct LoadTableOpSuffix;

/// # References
/// * [LocalObj](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#localobj)
#[derive(Debug, Symbol)]
#[value(0x60..=0x67)]
struct LocalObj(u8);

/// # References
/// * [MatchOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#matchop)
#[derive(Debug, Symbol)]
#[value(0x89)]
struct MatchOp;

/// # References
/// * [MatchOpcode](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#matchopcode)
#[derive(Debug, Symbol)]
struct MatchOpcode(ByteData);

/// # References
/// * [MethodFlags](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#methodflags)
#[io::register]
struct MethodFlags {
    arg_count: [bool; 3],
    serialized: bool,
    sync_level: [bool; 4],
}

impl MethodFlags {
    fn grow_tree(&self, _: &mut tree::Node, _: &tree::Path) {}

    fn number_of_arguments(&self) -> usize {
        self.read_arg_count_shift() as usize
    }

    fn parse_detail(&mut self, _: &mut tree::Node, _: &tree::Path) {}

    fn parse_overview(bytes: &[u8], _: bool) -> Option<(Self, &[u8])> {
        bytes
            .split_first()
            .map(|(byte, remaining_bytes)| (MethodFlagsRaw(*byte).into(), remaining_bytes))
    }

    fn parse_procedure<'a>(
        bytes: &'a [u8],
        _: bool,
        _: &mut tree::Node,
        _: &tree::Path,
    ) -> Option<(Self, &'a [u8])> {
        Self::parse_overview(bytes, false)
    }
}

/// # References
/// * [MethodInvocation](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#methodinvocation)
#[derive(Debug)]
struct MethodInvocation(NameString, TermArgList);

impl MethodInvocation {
    fn grow_tree(&self, _: &mut tree::Node, _: &tree::Path) {}

    fn parse_detail(&mut self, _: &mut tree::Node, _: &tree::Path) {}

    fn parse_overview(bytes: &[u8], _: bool) -> Option<(Self, &[u8])> {
        NameString::parse_overview(bytes, false)
            .map(|(name_string, bytes)| (Self(name_string, TermArgList::default()), bytes))
    }

    fn parse_procedure<'a>(
        bytes: &'a [u8],
        _: bool,
        tree: &mut tree::Node,
        current: &tree::Path,
    ) -> Option<(Self, &'a [u8])> {
        NameString::parse_procedure(bytes, false, tree, current).and_then(|(name_string, bytes)| {
            let relative: tree::Path = (&name_string).into();
            (!relative.is_empty()).then(|| {
                let number_of_arguments: usize =
                    tree.number_of_arguments_from_relative_path(current.clone(), relative);
                let (term_arg_list, bytes): (TermArgList, &[u8]) =
                    TermArgList::parse_procedure(bytes, tree, current, number_of_arguments)
                        .unwrap();
                (Self(name_string, term_arg_list), bytes)
            })
        })
    }
}

/// # References
/// * [MethodOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#methodop)
#[derive(Debug, Symbol)]
#[value(0x14)]
struct MethodOp;

/// # References
/// * [MidObj](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#midobj)
#[derive(Debug, Symbol)]
struct MidObj(TermArg);

/// # References
/// * [MidOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#midop)
#[derive(Debug, Symbol)]
#[value(0x9e)]
struct MidOp;

/// # References
/// * [ModOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#modop)
#[derive(Debug, Symbol)]
#[value(0x85)]
struct ModOp;

/// # References
/// * [MsecTime](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#msectime)
#[derive(Debug, Symbol)]
struct MsecTime(TermArg);

/// # References
/// * [MultiNamePath](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#multinamepath)
#[derive(Clone)]
struct MultiNamePath(MultiNamePrefix, SegCount, Vec<NameSeg>);

impl MultiNamePath {
    fn grow_tree(&self, _: &mut tree::Node, _: &tree::Path) {}

    fn parse_detail(&mut self, _: &mut tree::Node, _: &tree::Path) {}

    fn parse_overview(bytes: &[u8], _: bool) -> Option<(Self, &[u8])> {
        if let Some((multi_name_prefix, bytes)) = MultiNamePrefix::parse_overview(bytes, false)
            && let Some((seg_count @ SegCount(ByteData(number_of_name_segments)), bytes)) =
                SegCount::parse_overview(bytes, false)
        {
            let mut name_segments: Vec<NameSeg> = Vec::default();
            let mut bytes: &[u8] = bytes;
            for _ in 0..number_of_name_segments {
                let (name_segment, remaining_bytes) =
                    NameSeg::parse_overview(bytes, false).unwrap();
                name_segments.push(name_segment);
                bytes = remaining_bytes;
            }
            Some((
                MultiNamePath(multi_name_prefix, seg_count, name_segments),
                bytes,
            ))
        } else {
            None
        }
    }

    fn parse_procedure<'a>(
        bytes: &'a [u8],
        _: bool,
        _: &mut tree::Node,
        _: &tree::Path,
    ) -> Option<(Self, &'a [u8])> {
        Self::parse_overview(bytes, false)
    }
}

/// # References
/// * [MultiNamePrefix](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#multinameprefix)
#[derive(Clone, Debug, Symbol)]
#[value(0x2f)]
struct MultiNamePrefix;

/// # References
/// * [MultiplyOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#multiplyop)
#[derive(Debug, Symbol)]
#[value(0x77)]
struct MultiplyOp;

/// # References
/// * [MutexObject](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#mutexobject)
#[derive(Debug, Symbol)]
struct MutexObject(SuperName);

/// # References
/// * [MutexOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#mutexop)
#[derive(Debug, Symbol)]
struct MutexOp(ExtOpPrefix, MutexOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x01)]
struct MutexOpSuffix;

/// # References
/// * [NAndOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#nandop)
#[derive(Debug, Symbol)]
#[value(0x7c)]
struct NAndOp;

/// # References
/// * [NOrOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#norop)
#[derive(Debug, Symbol)]
#[value(0x7e)]
struct NOrOp;

/// # References
/// * [NameChar](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#namechar)
#[derive(Clone, Debug, Symbol)]
enum NameChar {
    DigitChar(DigitChar),
    LeadNameChar(LeadNameChar),
}

impl From<&NameChar> for char {
    fn from(name_char: &NameChar) -> Self {
        match name_char {
            NameChar::DigitChar(digit_char) => digit_char.into(),
            NameChar::LeadNameChar(lead_name_char) => lead_name_char.into(),
        }
    }
}

/// # References
/// * [NameOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#nameop)
#[derive(Debug, Symbol)]
#[value(0x08)]
struct NameOp;

/// # References
/// * [NamePath](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#namepath)
#[derive(Clone, Symbol)]
enum NamePath {
    NameSeg(NameSeg),
    DualNamePath(DualNamePath),
    MultiNamePath(MultiNamePath),
    NullName(NullName),
}

impl From<&NamePath> for Vec<tree::Hop> {
    fn from(name_path: &NamePath) -> Self {
        match name_path {
            NamePath::NameSeg(name_seg) => vec![name_seg.into()],
            NamePath::DualNamePath(DualNamePath(_, name_segs)) => {
                name_segs.iter().map(Into::into).collect()
            }
            NamePath::MultiNamePath(MultiNamePath(_, _, name_segs)) => {
                name_segs.iter().map(Into::into).collect()
            }
            NamePath::NullName(_) => Self::default(),
        }
    }
}

/// # References
/// * [NameSeg](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#nameseg)
#[derive(Clone, Symbol)]
struct NameSeg(LeadNameChar, [NameChar; 3]);

impl Debug for NameSeg {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        write!(formatter, "{:#x?}", self.to_string())
    }
}

impl Display for NameSeg {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        let Self(lead_name_char, name_chars) = self;
        write!(
            formatter,
            "{}",
            once::<char>(lead_name_char.into())
                .chain(name_chars.iter().map(Into::into))
                .collect::<String>()
                .trim_end_matches('_')
                .to_string()
        )
    }
}

impl From<&NameSeg> for Vec<tree::Hop> {
    fn from(name_seg: &NameSeg) -> Self {
        vec![name_seg.into()]
    }
}

impl From<&NameSeg> for tree::Hop {
    fn from(name_seg: &NameSeg) -> Self {
        Self::Child(name_seg.to_string())
    }
}

/// # References
/// * [NameSpaceModifierObj](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#namespacemodifierobj)
#[derive(Debug, Symbol)]
enum NameSpaceModifierObj {
    Alias(DefAlias),
    Name(DefName),
    Scope(DefScope),
}

/// # References
/// * [NameString](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#namestring)
#[derive(Clone, Symbol)]
enum NameString {
    Absolute(RootChar, NamePath),
    Relative(PrefixPath, NamePath),
}

impl Debug for NameString {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        write!(formatter, "{:#x?}", Into::<tree::Path>::into(self))
    }
}

impl From<&NameString> for Vec<tree::Hop> {
    fn from(name_string: &NameString) -> Self {
        match name_string {
            NameString::Absolute(root_char, name_path) => once(root_char.into())
                .chain(Into::<Self>::into(name_path))
                .collect(),
            NameString::Relative(prefix_path, name_path) => Into::<Self>::into(prefix_path)
                .into_iter()
                .chain(Into::<Self>::into(name_path))
                .collect(),
        }
    }
}

/// # References
/// * [NamedField](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#namedfield)
#[derive(Debug, Symbol)]
#[manual_grow_tree]
struct NamedField(NameSeg, FieldLength);

impl NamedField {
    fn grow_tree(&self, tree: &mut tree::Node, current: &tree::Path) {
        let Self(name_seg, _) = self;
        let name: tree::Path = name_seg.into();
        tree.add(current.clone() / name, tree::Object::NamedField);
    }
}

/// # References
/// * [NamedObj](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#namedobj)
#[derive(Debug, Symbol)]
enum NamedObj {
    BankField(DefBankField),
    CreateBitField(DefCreateBitField),
    CreateByteField(DefCreateByteField),
    CreateDWordField(DefCreateDWordField),
    CreateField(DefCreateField),
    CreateQWordField(DefCreateQWordField),
    CreateWordField(DefCreateWordField),
    DataRegion(DefDataRegion),
    Device(DefDevice),
    Event(DefEvent),
    External(DefExternal),
    Field(DefField),
    IndexField(DefIndexField),
    Method(DefMethod),
    Mutex(DefMutex),
    OpRegion(DefOpRegion),
    PowerRes(DefPowerRes),
    Processor(DefProcessor),
    ThermalZone(DefThermalZone),
}

/// # References
/// * [NoopOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#noopop)
#[derive(Debug, Symbol)]
#[value(0xa3)]
struct NoopOp;

/// # References
/// * [NotOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#notop)
#[derive(Debug, Symbol)]
#[value(0x80)]
struct NotOp;

/// # References
/// * [NotifyObject](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#notifyobject)
#[derive(Debug, Symbol)]
struct NotifyObject(SuperName);

/// # References
/// * [NotifyOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#notifyop)
#[derive(Debug, Symbol)]
#[value(0x86)]
struct NotifyOp;

/// # References
/// * [NotifyValue](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#notifyvalue)
#[derive(Debug, Symbol)]
struct NotifyValue(TermArg);

/// # References
/// * [NullChar](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#nullchar)
#[derive(Debug, Symbol)]
#[value(0x00)]
struct NullChar;

/// # References
/// * [NullName](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#nullname)
#[derive(Clone, Debug, Symbol)]
#[value(0x00)]
struct NullName;

/// # References
/// * [NumBits](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#numbits)
#[derive(Debug, Symbol)]
struct NumBits(TermArg);

/// # References
/// * [NumElements](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#numelements)
#[derive(Debug, Symbol)]
struct NumElements(ByteData);

/// # References
/// * [ObjReference](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#objreference)
#[derive(Debug, Symbol)]
struct ObjReference(TermArg);

/// # References
/// * [Object](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#object)
#[derive(Debug, Symbol)]
enum Object {
    NameSpaceModifierObj(NameSpaceModifierObj),
    NamedObj(NamedObj),
}

/// # References
/// * [Advanced Configuration and Power Interface Specification](https://uefi.org/sites/default/files/resources/ACPI_5_1release.pdf) 20.2.5 Term Objects Encoding
#[derive(Debug, Symbol)]
struct ObjectList(Vec<Object>);

/// # References
/// * [ObjectType](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#objecttype)
#[derive(Debug, Symbol)]
struct ObjectType(ByteData);

/// # References
/// * [ObjectTypeOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#objecttypeop)
#[derive(Debug, Symbol)]
#[value(0x8e)]
struct ObjectTypeOp;

/// # References
/// * [OneOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#oneop)
#[derive(Debug, Symbol)]
#[value(0x01)]
struct OneOp;

/// # References
/// * [OnesOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#onesop)
#[derive(Debug, Symbol)]
#[value(0xff)]
struct OnesOp;

/// # References
/// * [OpRegionOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#opregionop)
#[derive(Debug, Symbol)]
struct OpRegionOp(ExtOpPrefix, OpRegionOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x80)]
struct OpRegionOpSuffix;

/// # References
/// * [Operand](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#operand)
#[derive(Debug, Symbol)]
struct Operand(TermArg);

/// # References
/// * [OrOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#orop)
#[derive(Debug, Symbol)]
#[value(0x7d)]
struct OrOp;

/// # References
/// * [PackageElement](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#packageelement)
#[derive(Debug, Symbol)]
enum PackageElement {
    DataRefObject(DataRefObject),
    NameString(NameString),
}

/// # References
/// * [PackageElementList](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#packageelementlist)
#[derive(Debug, Symbol)]
struct PackageElementList(Vec<PackageElement>);

/// # References
/// * [PackageOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#packageop)
#[derive(Debug, Symbol)]
#[value(0x12)]
struct PackageOp;

/// # References
/// * [ParentPrefixChar](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#parentprefixchar)
#[derive(Clone, Symbol)]
#[value('^')]
struct ParentPrefixChar;

impl From<&ParentPrefixChar> for tree::Hop {
    fn from(_: &ParentPrefixChar) -> Self {
        Self::Parent
    }
}

/// # References
/// * [Advanced Configuration and Power Interface Specification](https://uefi.org/sites/default/files/resources/ACPI_5_1release.pdf) 20.2.5.2 Named Objects Encoding
#[derive(Debug, Symbol)]
struct PblkAddr(DWordData);

/// # References
/// * [Advanced Configuration and Power Interface Specification](https://uefi.org/sites/default/files/resources/ACPI_5_1release.pdf) 20.2.5.2 Named Objects Encoding
#[derive(Debug, Symbol)]
struct PblkLen(ByteData);

/// # References
/// * [PkgLeadByte](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#pkgleadbyte)
#[io::register]
struct PkgLeadByte {
    length: [bool; 6],
    byte_data_count: [bool; 2],
}

impl PkgLeadByte {
    fn byte_data_count(&self) -> usize {
        self.read_byte_data_count_shift() as usize
    }

    fn parse_overview(bytes: &[u8], _: bool) -> Option<(Self, &[u8])> {
        bytes
            .split_first()
            .map(|(byte, remaining_bytes)| (PkgLeadByteRaw(*byte).into(), remaining_bytes))
    }

    fn parse_procedure<'a>(
        bytes: &'a [u8],
        _: bool,
        _: &mut tree::Node,
        _: &tree::Path,
    ) -> Option<(Self, &'a [u8])> {
        Self::parse_overview(bytes, false)
    }
}

/// # References
/// * [PkgLength](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#pkglength)
struct PkgLength(PkgLeadByte, Vec<ByteData>);

impl PkgLength {
    fn my_length(&self) -> usize {
        let Self(_, option_bytes) = self;
        1 + option_bytes.len()
    }

    fn pkg_length(&self) -> usize {
        let Self(pkg_lead_byte, lengths) = self;
        (lengths
            .iter()
            .rev()
            .map(|ByteData(byte)| *byte as usize)
            .fold(0, |length, byte| (length << u8::BITS) + byte)
            << 4)
            + pkg_lead_byte.read_length_shift() as usize
    }

    fn parse_overview(bytes: &[u8], _: bool) -> Option<(Self, &[u8], &[u8])> {
        let (pkg_lead_byte, mut remaining_bytes): (PkgLeadByte, &[u8]) =
            PkgLeadByte::parse_overview(bytes, false).unwrap();
        let mut lengths: Vec<ByteData> = Vec::default();
        for _ in 0..pkg_lead_byte.byte_data_count() {
            let (length, bytes) = ByteData::parse_overview(remaining_bytes, false).unwrap();
            lengths.push(length);
            remaining_bytes = bytes;
        }
        let pkg_length: Self = Self(pkg_lead_byte, lengths);
        let (pkg_bytes, remaining_bytes): (&[u8], &[u8]) =
            remaining_bytes.split_at(pkg_length.pkg_length() - pkg_length.my_length());
        Some((pkg_length, pkg_bytes, remaining_bytes))
    }

    fn parse_procedure<'a>(
        bytes: &'a [u8],
        _: bool,
        _: &mut tree::Node,
        _: &tree::Path,
    ) -> Option<(Self, &'a [u8], &'a [u8])> {
        Self::parse_overview(bytes, false)
    }
}

impl Debug for PkgLength {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter
            .debug_tuple("PkgLength")
            .field(&self.pkg_length())
            .finish()
    }
}

/// # References
/// * [PowerResOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#powerresop)
#[derive(Debug, Symbol)]
struct PowerResOp(ExtOpPrefix, PowerResOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x84)]
struct PowerResOpSuffix;

/// # References
/// * [Predicate](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#predicate)
#[derive(Debug, Symbol)]
struct Predicate(TermArg);

/// # References
/// * [PrefixPath](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#prefixpath)
#[derive(Clone, Symbol)]
struct PrefixPath(Vec<ParentPrefixChar>);

impl From<&PrefixPath> for Vec<tree::Hop> {
    fn from(PrefixPath(parent_prefix_chars): &PrefixPath) -> Self {
        parent_prefix_chars.iter().map(Into::into).collect()
    }
}

/// # References
/// * [Advanced Configuration and Power Interface Specification](https://uefi.org/sites/default/files/resources/ACPI_5_1release.pdf) 20.2.5.2 Named Objects Encoding
#[derive(Debug, Symbol)]
struct ProcId(ByteData);

#[derive(Debug, Symbol)]
#[manual_parse_detail]
enum Procedure {
    Raw(ByteList),
    Analyzed(TermList),
}

impl Procedure {
    fn parse_detail(&mut self, tree: &mut tree::Node, current: &tree::Path) {
        if let Self::Raw(byte_list) = self {
            let byte_list: Vec<u8> = (&byte_list.clone()).into();
            let (term_list, bytes): (TermList, &[u8]) =
                TermList::parse_procedure(&byte_list, true, tree, current).unwrap();
            assert!(bytes.is_empty());
            *self = Self::Analyzed(term_list);
        } else {
            panic!();
        }
    }
}

/// # References
/// * [Advanced Configuration and Power Interface Specification](https://uefi.org/sites/default/files/resources/ACPI_5_1release.pdf) 20.2.5.2 Named Objects Encoding
#[derive(Debug, Symbol)]
struct ProcessorOp(ExtOpPrefix, ProcessorOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x83)]
struct ProcessorOpSuffix;

/// # References
/// * [QWordConst](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#qwordconst)
#[derive(Symbol)]
struct QWordConst(QWordPrefix, QWordData);

impl Debug for QWordConst {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        write!(formatter, "{:#018x?}", Into::<u64>::into(self))
    }
}

impl From<&QWordConst> for u64 {
    fn from(QWordConst(_, qword_data): &QWordConst) -> Self {
        qword_data.into()
    }
}

/// # References
/// * [QWordData](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#qworddata)
#[derive(Symbol)]
struct QWordData([DWordData; 2]);

impl Debug for QWordData {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        write!(formatter, "{:#18x?}", Into::<u64>::into(self))
    }
}

impl From<&QWordData> for u64 {
    fn from(QWordData(dword_data): &QWordData) -> Self {
        dword_data
            .iter()
            .map(Into::<u32>::into)
            .fold(0, |qword_data, dword_data| {
                (qword_data << u32::BITS) + dword_data as Self
            })
    }
}

/// # References
/// * [QWordPrefix](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#qwordprefix)
#[derive(Debug, Symbol)]
#[value(0x0e)]
struct QWordPrefix;

/// # References
/// * [Quotient](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#remainder)
#[derive(Debug, Symbol)]
struct Quotient(Target);

/// # References
/// * [RefOfOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#refofop)
#[derive(Debug, Symbol)]
#[value(0x71)]
struct RefOfOp;

/// # References
/// * [ReferenceTypeOpcode](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#referencetypeopcode)
#[derive(Debug, Symbol)]
enum ReferenceTypeOpcode {
    RefOf(DefRefOf),
    DerefOf(DefDerefOf),
    Index(DefIndex),
}

/// # References
/// * [RegionLen](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#regionlen)
#[derive(Debug, Symbol)]
struct RegionLen(TermArg);

/// # References
/// * [RegionOffset](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#regionoffset)
#[derive(Debug, Symbol)]
struct RegionOffset(TermArg);

/// # References
/// * [RegionSpace](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#regionspace)
#[derive(Debug, Symbol)]
struct RegionSpace(ByteData);

/// # References
/// * [ReleaseOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#releaseop)
#[derive(Debug, Symbol)]
struct ReleaseOp(ExtOpPrefix, ReleaseOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x27)]
struct ReleaseOpSuffix;

/// # References
/// * [Remainder](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#remainder)
#[derive(Debug, Symbol)]
struct Remainder(Target);

/// # References
/// * [ReservedField](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#reservedfield)
#[derive(Debug, Symbol)]
struct ReservedField(ReservedFieldOp, FieldLength);

#[derive(Debug, Symbol)]
#[value(0x00)]
struct ReservedFieldOp;

/// # References
/// * [ResetOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#resetop)
#[derive(Debug, Symbol)]
struct ResetOp(ExtOpPrefix, ResetOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x26)]
struct ResetOpSuffix;

/// # References
/// * [ResourceOrder](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#resourceorder)
#[derive(Debug, Symbol)]
struct ResourceOrder(WordData);

/// # References
/// * [ReturnOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#returnop)
#[derive(Debug, Symbol)]
#[value(0xa4)]
struct ReturnOp;

/// # References
/// * [RevisionOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#revisionop)
#[derive(Debug, Symbol)]
struct RevisionOp(ExtOpPrefix, RevisionOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x30)]
struct RevisionOpSuffix;

/// # References
/// * [RootChar](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#rootchar)
#[derive(Clone, Debug, Symbol)]
#[value('\\')]
struct RootChar;

impl From<&RootChar> for tree::Hop {
    fn from(_: &RootChar) -> Self {
        Self::Root
    }
}

/// # References
/// * [ScopeOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#scopeop)
#[derive(Debug, Symbol)]
#[value(0x10)]
struct ScopeOp;

/// # References
/// * [SearchPkg](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#searchpkg)
#[derive(Debug, Symbol)]
struct SearchPkg(TermArg);

/// # References
/// * [SegCount](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#segcount)
#[derive(Clone, Debug, Symbol)]
struct SegCount(ByteData);

/// # References
/// * [ShiftCount](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#shiftcount)
#[derive(Debug, Symbol)]
struct ShiftCount(TermArg);

/// # References
/// * [ShiftLeftOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#shiftleftop)
#[derive(Debug, Symbol)]
#[value(0x79)]
struct ShiftLeftOp;

/// # References
/// * [ShiftRightOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#shiftrightop)
#[derive(Debug, Symbol)]
#[value(0x7a)]
struct ShiftRightOp;

/// # References
/// * [SignalOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#signalop)
#[derive(Debug, Symbol)]
struct SignalOp(ExtOpPrefix, SignalOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x24)]
struct SignalOpSuffix;

/// # References
/// * [SimpleName](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#simplename)
#[derive(Debug, Symbol)]
enum SimpleName {
    NameString(NameString),
    ArgObj(ArgObj),
    LocalObj(LocalObj),
}

/// # References
/// * [SizeOfOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#sizeofop)
#[derive(Debug, Symbol)]
#[value(0x87)]
struct SizeOfOp;

/// # References
/// * [SleepOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#sleepop)
#[derive(Debug, Symbol)]
struct SleepOp(ExtOpPrefix, SleepOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x22)]
struct SleepOpSuffix;

/// # References
/// * [SourceBuff](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#sourcebuff)
#[derive(Debug, Symbol)]
struct SourceBuff(TermArg);

/// # References
/// * [StallOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#stallop)
#[derive(Debug, Symbol)]
struct StallOp(ExtOpPrefix, StallOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x21)]
struct StallOpSuffix;

/// # References
/// * [StartIndex](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#startindex)
#[derive(Debug, Symbol)]
struct StartIndex(TermArg);

/// # References
/// * [StatementOpcode](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#statementopcode)
#[derive(Debug, Symbol)]
enum StatementOpcode {
    Break(DefBreak),
    BreakPoint(DefBreakPoint),
    Continue(DefContinue),
    Fatal(DefFatal),
    IfElse(DefIfElse),
    /// * [Advanced Configuration and Power Interface (ACPI) Specification, version 6.3](https://uefi.org/sites/default/files/resources/ACPI_6_3_May16.pdf) 20.2.5.3 Type 1 Opcodes Encoding
    Load(DefLoad),
    Noop(DefNoop),
    Notify(DefNotify),
    Release(DefRelease),
    Reset(DefReset),
    Return(DefReturn),
    Signal(DefSignal),
    Sleep(DefSleep),
    Stall(DefStall),
    While(DefWhile),
}

/// # References
/// * [StoreOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#storeop)
#[derive(Debug, Symbol)]
#[value(0x70)]
struct StoreOp;

/// # References
/// * [String](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#aml-string)
#[derive(Symbol)]
struct Str(StringPrefix, AsciiCharList, NullChar);

impl Debug for Str {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        write!(formatter, "{:#x?}", self.to_string())
    }
}

impl Display for Str {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        write!(formatter, "{}", self.1)
    }
}

/// # References
/// * [StringPrefix](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#stringprefix)
#[derive(Debug, Symbol)]
#[value(0x0d)]
struct StringPrefix;

/// # References
/// * [SubtractOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#subtractop)
#[derive(Debug, Symbol)]
#[value(0x74)]
struct SubtractOp;

/// # References
/// * [SuperName](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#supername)
#[derive(Debug, Symbol)]
enum SuperName {
    SimpleName(SimpleName),
    DebugObj(DebugObj),
    ReferenceTypeOpcode(Box<ReferenceTypeOpcode>),
}

/// # References
/// * [SyncFlags](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#syncflags)
#[io::register]
struct SyncFlags {
    sync_level: [bool; 4],
    __: [bool; 4],
}

impl SyncFlags {
    fn grow_tree(&self, _: &mut tree::Node, _: &tree::Path) {}

    fn parse_detail(&mut self, _: &mut tree::Node, _: &tree::Path) {}

    fn parse_overview(bytes: &[u8], _: bool) -> Option<(Self, &[u8])> {
        bytes
            .split_first()
            .map(|(byte, remaining_bytes)| (SyncFlagsRaw(*byte).into(), remaining_bytes))
    }

    fn parse_procedure<'a>(
        bytes: &'a [u8],
        _: bool,
        _: &mut tree::Node,
        _: &tree::Path,
    ) -> Option<(Self, &'a [u8])> {
        Self::parse_overview(bytes, false)
    }
}

/// # References
/// * [SystemLevel](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#systemlevel)
#[derive(Debug, Symbol)]
struct SystemLevel(ByteData);

/// # References
/// * [Target](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#target)
#[derive(Debug, Symbol)]
enum Target {
    SuperName(SuperName),
    NullName(NullName),
}

/// # References
/// * [TermArg](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#termarg)
#[derive(Debug, Symbol)]
enum TermArg {
    ExpressionOpcode(Box<ExpressionOpcode>),
    DataObject(Box<DataObject>),
    ArgObj(ArgObj),
    LocalObj(LocalObj),
}

/// # References
/// * [TermArgList](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#termarglist)
#[derive(Debug, Default)]
struct TermArgList(Vec<TermArg>);

impl TermArgList {
    fn grow_tree(&self, _: &mut tree::Node, _: &tree::Path) {}

    fn parse_detail(&mut self, _: &mut tree::Node, _: &tree::Path) {}

    fn parse_procedure<'a>(
        mut bytes: &'a [u8],
        tree: &mut tree::Node,
        current: &tree::Path,
        number_of_arguments: usize,
    ) -> Option<(Self, &'a [u8])> {
        let mut term_args: Vec<TermArg> = Vec::default();
        for _ in 0..number_of_arguments {
            let (term_arg, remaining_bytes) =
                TermArg::parse_procedure(bytes, false, tree, current).unwrap();
            term_args.push(term_arg);
            bytes = remaining_bytes;
        }
        Some((Self(term_args), bytes))
    }
}

/// # References
/// * [TermList](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#termlist)
#[derive(Debug, Symbol)]
pub struct TermList(Vec<TermObj>);

impl From<&TermList> for tree::Node {
    fn from(term_list: &TermList) -> Self {
        let mut node: Self = Self::default();
        let path: tree::Path = tree::Path::default();
        term_list.grow_tree(&mut node, &path);
        node
    }
}

impl From<&[u8]> for TermList {
    fn from(term_list: &[u8]) -> Self {
        let (mut term_list, bytes): (Self, &[u8]) = Self::parse_overview(term_list, true).unwrap();
        assert!(bytes.is_empty());
        let mut tree: tree::Node = (&term_list).into();
        let current: tree::Path = tree::Path::default();
        term_list.parse_detail(&mut tree, &current);
        term_list
    }
}

/// # References
/// * [TermObj](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#termobj)
#[derive(Debug, Symbol)]
enum TermObj {
    Object(Object),
    StatementOpcode(StatementOpcode),
    ExpressionOpcode(ExpressionOpcode),
}

/// # References
/// * [ThermalZoneOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#thermalzoneop)
#[derive(Debug, Symbol)]
struct ThermalZoneOp(ExtOpPrefix, ThermalZoneOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x85)]
struct ThermalZoneOpSuffix;

/// # References
/// * [Timeout](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#timeout)
#[derive(Debug, Symbol)]
struct Timeout(WordData);

/// # References
/// * [TimerOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#timerop)
#[derive(Debug, Symbol)]
struct TimerOp(ExtOpPrefix, TimerOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x33)]
struct TimerOpSuffix;

/// # References
/// * [ToBcdOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#tobcdop)
#[derive(Debug, Symbol)]
struct ToBcdOp(ExtOpPrefix, ToBcdOpSuffix);

/// # References
/// * [ToBufferOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#tobufferop)
#[derive(Debug, Symbol)]
#[value(0x96)]
struct ToBufferOp;

#[derive(Debug, Symbol)]
#[value(0x29)]
struct ToBcdOpSuffix;

/// # References
/// * [ToDecimalStringOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#todecimalstringop)
#[derive(Debug, Symbol)]
#[value(0x97)]
struct ToDecimalStringOp;

/// # References
/// * [ToHexStringOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#tohexstringop)
#[derive(Debug, Symbol)]
#[value(0x98)]
struct ToHexStringOp;

/// # References
/// * [ToIntegerOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#tointegerop)
#[derive(Debug, Symbol)]
#[value(0x99)]
struct ToIntegerOp;

/// # References
/// * [ToStringOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#tostringop)
#[derive(Debug, Symbol)]
#[value(0x9c)]
struct ToStringOp;

#[derive(Clone, Debug, Symbol)]
#[value('_')]
struct Underscore;

impl From<&Underscore> for char {
    fn from(_: &Underscore) -> Self {
        '_'
    }
}

#[derive(Clone, Debug, Symbol)]
#[value('A'..='Z')]
struct Uppercase(char);

impl From<&Uppercase> for char {
    fn from(Uppercase(uppercase): &Uppercase) -> Self {
        *uppercase
    }
}

/// # References
/// * [UsecTime](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#usectime)
#[derive(Debug, Symbol)]
struct UsecTime(TermArg);

/// # References
/// * [VarNumElements](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#varnumelements)
#[derive(Debug, Symbol)]
struct VarNumElements(TermArg);

/// # References
/// * [VarPackageOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#varpackageop)
#[derive(Debug, Symbol)]
#[value(0x13)]
struct VarPackageOp;

/// # References
/// * [WaitOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#waitop)
#[derive(Debug, Symbol)]
struct WaitOp(ExtOpPrefix, WaitOpSuffix);

#[derive(Debug, Symbol)]
#[value(0x25)]
struct WaitOpSuffix;

/// # References
/// * [WhileOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#whileop)
#[derive(Debug, Symbol)]
#[value(0xa2)]
struct WhileOp;

/// # References
/// * [WordConst](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#wordconst)
#[derive(Symbol)]
struct WordConst(WordPrefix, WordData);

impl Debug for WordConst {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        write!(formatter, "{:#06x?}", Into::<u16>::into(self))
    }
}

impl From<&WordConst> for u16 {
    fn from(WordConst(_, word_data): &WordConst) -> Self {
        word_data.into()
    }
}

/// # References
/// * [WordData](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#worddata)
#[derive(Symbol)]
struct WordData([ByteData; 2]);

impl Debug for WordData {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        write!(formatter, "{:#06x?}", Into::<u16>::into(self))
    }
}

impl From<&WordData> for u16 {
    fn from(WordData(byte_data): &WordData) -> Self {
        byte_data
            .iter()
            .map(Into::<u8>::into)
            .fold(0, |word_data, byte_data| {
                (word_data << u8::BITS) + byte_data as Self
            })
    }
}

/// # References
/// * [WordPrefix](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#wordprefix)
#[derive(Debug, Symbol)]
#[value(0x0b)]
struct WordPrefix;

/// # References
/// * [XOrOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#xorop)
#[derive(Debug, Symbol)]
#[value(0x7f)]
struct XOrOp;

/// # References
/// * [ZeroOp](https://uefi.org/specs/ACPI/6.6/20_AML_Specification.html#zeroop)
#[derive(Debug, Symbol)]
#[value(0x00)]
struct ZeroOp;
