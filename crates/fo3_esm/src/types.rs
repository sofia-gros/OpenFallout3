//! # ESM 基本型定義
//!
//! 4文字シグネチャ (FourCC)、FormID、境界ボックス等の基本型。
//! 参照元: `references/openmw/components/esm4/reader.hpp`

use std::fmt;

/// 4文字の ASCII シグネチャ（レコード型やサブレコード型を表す）。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FourCC(pub [u8; 4]);

impl FourCC {
    pub const fn new(b: &[u8; 4]) -> Self {
        FourCC(*b)
    }

    /// ASCII 文字列として取得（無効な UTF-8 の場合はフォールバック）。
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.0).unwrap_or("????")
    }
}

impl fmt::Debug for FourCC {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FourCC(\"{}\")", self.as_str())
    }
}

impl fmt::Display for FourCC {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl From<[u8; 4]> for FourCC {
    fn from(b: [u8; 4]) -> Self {
        FourCC(b)
    }
}

impl From<&[u8; 4]> for FourCC {
    fn from(b: &[u8; 4]) -> Self {
        FourCC(*b)
    }
}

// 主要な FourCC 定数
pub const REC_TES4: FourCC = FourCC(*b"TES4");
pub const REC_GRUP: FourCC = FourCC(*b"GRUP");
pub const REC_GMST: FourCC = FourCC(*b"GMST");
pub const REC_IMGS: FourCC = FourCC(*b"IMGS");
pub const REC_IMAD: FourCC = FourCC(*b"IMAD");
pub const REC_STAT: FourCC = FourCC(*b"STAT");
pub const REC_TACT: FourCC = FourCC(*b"TACT");
pub const REC_SCOL: FourCC = FourCC(*b"SCOL");
pub const REC_DOOR: FourCC = FourCC(*b"DOOR");
pub const REC_ACTI: FourCC = FourCC(*b"ACTI");
pub const REC_FURN: FourCC = FourCC(*b"FURN");
pub const REC_CONT: FourCC = FourCC(*b"CONT");
pub const REC_MSTT: FourCC = FourCC(*b"MSTT");
pub const REC_TERM: FourCC = FourCC(*b"TERM");
pub const REC_SCPT: FourCC = FourCC(*b"SCPT");
pub const REC_GLOB: FourCC = FourCC(*b"GLOB");
pub const REC_LIGH: FourCC = FourCC(*b"LIGH");
pub const REC_MISC: FourCC = FourCC(*b"MISC");
pub const REC_BOOK: FourCC = FourCC(*b"BOOK");
pub const REC_ALCH: FourCC = FourCC(*b"ALCH");
pub const REC_KEYM: FourCC = FourCC(*b"KEYM");
pub const REC_WEAP: FourCC = FourCC(*b"WEAP");
pub const REC_AMMO: FourCC = FourCC(*b"AMMO");
pub const REC_ARMO: FourCC = FourCC(*b"ARMO");
pub const REC_NPC_: FourCC = FourCC(*b"NPC_");
pub const REC_CREA: FourCC = FourCC(*b"CREA");
pub const REC_CELL: FourCC = FourCC(*b"CELL");
pub const REC_WRLD: FourCC = FourCC(*b"WRLD");
pub const REC_REFR: FourCC = FourCC(*b"REFR");
pub const REC_ACHR: FourCC = FourCC(*b"ACHR");
pub const REC_ACRE: FourCC = FourCC(*b"ACRE");
pub const REC_LAND: FourCC = FourCC(*b"LAND");
pub const REC_NAVM: FourCC = FourCC(*b"NAVM");
pub const REC_LGTM: FourCC = FourCC(*b"LGTM");
pub const REC_LTEX: FourCC = FourCC(*b"LTEX");
pub const REC_TXST: FourCC = FourCC(*b"TXST");
pub const REC_OTFT: FourCC = FourCC(*b"OTFT");
pub const REC_HAIR: FourCC = FourCC(*b"HAIR");
pub const REC_LVLI: FourCC = FourCC(*b"LVLI");
pub const REC_DIAL: FourCC = FourCC(*b"DIAL");
pub const REC_INFO: FourCC = FourCC(*b"INFO");
pub const REC_QUST: FourCC = FourCC(*b"QUST");
pub const REC_PACK: FourCC = FourCC(*b"PACK");
pub const REC_IDLE: FourCC = FourCC(*b"IDLE");
pub const REC_ANIO: FourCC = FourCC(*b"ANIO");
pub const REC_MESG: FourCC = FourCC(*b"MESG");
pub const REC_SOUN: FourCC = FourCC(*b"SOUN");
pub const REC_PROJ: FourCC = FourCC(*b"PROJ");
pub const REC_EXPL: FourCC = FourCC(*b"EXPL");
pub const REC_IPCT: FourCC = FourCC(*b"IPCT");
pub const REC_IPDS: FourCC = FourCC(*b"IPDS");
pub const REC_CSTY: FourCC = FourCC(*b"CSTY");
pub const REC_BPTD: FourCC = FourCC(*b"BPTD");
pub const REC_LVLC: FourCC = FourCC(*b"LVLC");
pub const REC_RGDL: FourCC = FourCC(*b"RGDL");
pub const REC_AVIF: FourCC = FourCC(*b"AVIF");
pub const REC_RACE: FourCC = FourCC(*b"RACE");
pub const REC_CLAS: FourCC = FourCC(*b"CLAS");
pub const REC_PERK: FourCC = FourCC(*b"PERK");
pub const REC_FACT: FourCC = FourCC(*b"FACT");
pub const REC_EYES: FourCC = FourCC(*b"EYES");
pub const REC_HDPT: FourCC = FourCC(*b"HDPT");
pub const REC_VTYP: FourCC = FourCC(*b"VTYP");
pub const REC_SPEL: FourCC = FourCC(*b"SPEL");
pub const REC_MGEF: FourCC = FourCC(*b"MGEF");
pub const REC_ENCH: FourCC = FourCC(*b"ENCH");
pub const REC_EFSH: FourCC = FourCC(*b"EFSH");
pub const REC_INGR: FourCC = FourCC(*b"INGR");
pub const REC_WTHR: FourCC = FourCC(*b"WTHR");
pub const REC_CLMT: FourCC = FourCC(*b"CLMT");
pub const REC_WATR: FourCC = FourCC(*b"WATR");
pub const REC_PWAT: FourCC = FourCC(*b"PWAT");
pub const REC_REGN: FourCC = FourCC(*b"REGN");
pub const REC_GRAS: FourCC = FourCC(*b"GRAS");
pub const REC_TREE: FourCC = FourCC(*b"TREE");
pub const REC_MUSC: FourCC = FourCC(*b"MUSC");
pub const REC_NOTE: FourCC = FourCC(*b"NOTE");
pub const REC_ASPC: FourCC = FourCC(*b"ASPC");

pub const SUB_EDID: FourCC = FourCC(*b"EDID");
pub const SUB_DNAM: FourCC = FourCC(*b"DNAM");
pub const SUB_BNAM: FourCC = FourCC(*b"BNAM");
pub const SUB_VNAM: FourCC = FourCC(*b"VNAM");
pub const SUB_RNAM: FourCC = FourCC(*b"RNAM");
pub const SUB_UNAM: FourCC = FourCC(*b"UNAM");
pub const SUB_NAM1: FourCC = FourCC(*b"NAM1");
pub const SUB_NAM3: FourCC = FourCC(*b"NAM3");
pub const SUB_NAM4: FourCC = FourCC(*b"NAM4");
pub const SUB_XNAM: FourCC = FourCC(*b"XNAM");
pub const SUB_YNAM: FourCC = FourCC(*b"YNAM");
pub const SUB_XCIM: FourCC = FourCC(*b"XCIM");
pub const SUB_XLOD: FourCC = FourCC(*b"XLOD");

pub const SUB_PKDT: FourCC = FourCC(*b"PKDT");
pub const SUB_PLDT: FourCC = FourCC(*b"PLDT");
pub const SUB_PTDT: FourCC = FourCC(*b"PTDT");
pub const SUB_PSDT: FourCC = FourCC(*b"PSDT");
pub const SUB_LVLO: FourCC = FourCC(*b"LVLO");
pub const SUB_LVLD: FourCC = FourCC(*b"LVLD");
pub const SUB_LVLF: FourCC = FourCC(*b"LVLF");
pub const SUB_HEDR: FourCC = FourCC(*b"HEDR");
pub const SUB_VTCK: FourCC = FourCC(*b"VTCK");
pub const SUB_CNAM: FourCC = FourCC(*b"CNAM");
pub const SUB_SNAM: FourCC = FourCC(*b"SNAM");
pub const SUB_INAM: FourCC = FourCC(*b"INAM");
pub const SUB_ANAM: FourCC = FourCC(*b"ANAM");
pub const SUB_IDLA: FourCC = FourCC(*b"IDLA");
pub const SUB_IDLC: FourCC = FourCC(*b"IDLC");
pub const SUB_IDLT: FourCC = FourCC(*b"IDLT");
pub const SUB_IDLF: FourCC = FourCC(*b"IDLF");
pub const SUB_DOFT: FourCC = FourCC(*b"DOFT");
pub const SUB_CNTO: FourCC = FourCC(*b"CNTO");
pub const SUB_MAST: FourCC = FourCC(*b"MAST");
pub const SUB_DATA: FourCC = FourCC(*b"DATA");
pub const SUB_HNAM: FourCC = FourCC(*b"HNAM");
pub const SUB_ICON: FourCC = FourCC(*b"ICON");
pub const SUB_GNAM: FourCC = FourCC(*b"GNAM");
pub const SUB_TNAM: FourCC = FourCC(*b"TNAM");
pub const SUB_TX00: FourCC = FourCC(*b"TX00");
pub const SUB_TX01: FourCC = FourCC(*b"TX01");
pub const SUB_OBND: FourCC = FourCC(*b"OBND");
pub const SUB_MODL: FourCC = FourCC(*b"MODL");
pub const SUB_MODB: FourCC = FourCC(*b"MODB");
pub const SUB_MODT: FourCC = FourCC(*b"MODT");
pub const SUB_FULL: FourCC = FourCC(*b"FULL");
pub const SUB_NAME: FourCC = FourCC(*b"NAME");
pub const SUB_XSCL: FourCC = FourCC(*b"XSCL");
pub const SUB_XCLC: FourCC = FourCC(*b"XCLC");
pub const SUB_XCLL: FourCC = FourCC(*b"XCLL");
pub const SUB_LTMP: FourCC = FourCC(*b"LTMP");
pub const SUB_LNAM: FourCC = FourCC(*b"LNAM");
pub const SUB_XXXX: FourCC = FourCC(*b"XXXX");
pub const SUB_VHGT: FourCC = FourCC(*b"VHGT");
pub const SUB_VNML: FourCC = FourCC(*b"VNML");
pub const SUB_VCLR: FourCC = FourCC(*b"VCLR");
pub const SUB_BTXT: FourCC = FourCC(*b"BTXT");
pub const SUB_ATXT: FourCC = FourCC(*b"ATXT");
pub const SUB_VTXT: FourCC = FourCC(*b"VTXT");
pub const SUB_WNAM: FourCC = FourCC(*b"WNAM");
pub const SUB_ENAM: FourCC = FourCC(*b"ENAM");
pub const SUB_PKID: FourCC = FourCC(*b"PKID");
pub const SUB_HCLR: FourCC = FourCC(*b"HCLR");
pub const SUB_SCRI: FourCC = FourCC(*b"SCRI");
pub const SUB_NAM2: FourCC = FourCC(*b"NAM2");
pub const SUB_XTEL: FourCC = FourCC(*b"XTEL");
pub const SUB_XLKR: FourCC = FourCC(*b"XLKR");
pub const SUB_XPRM: FourCC = FourCC(*b"XPRM");
pub const SUB_XLOC: FourCC = FourCC(*b"XLOC");
pub const SUB_XESP: FourCC = FourCC(*b"XESP");
pub const SUB_XMRK: FourCC = FourCC(*b"XMRK");
pub const SUB_XOWN: FourCC = FourCC(*b"XOWN");
pub const SUB_XRNK: FourCC = FourCC(*b"XRNK");
pub const SUB_XCNT: FourCC = FourCC(*b"XCNT");
pub const SUB_XEMI: FourCC = FourCC(*b"XEMI");
pub const SUB_XLIG: FourCC = FourCC(*b"XLIG");
pub const SUB_XRDS: FourCC = FourCC(*b"XRDS");
pub const SUB_FGGS: FourCC = FourCC(*b"FGGS");
pub const SUB_FGGA: FourCC = FourCC(*b"FGGA");
pub const SUB_FGTS: FourCC = FourCC(*b"FGTS");
pub const SUB_INDX: FourCC = FourCC(*b"INDX");
pub const SUB_QSDT: FourCC = FourCC(*b"QSDT");
pub const SUB_QSTA: FourCC = FourCC(*b"QSTA");
pub const SUB_QSTI: FourCC = FourCC(*b"QSTI");
pub const SUB_NNAM: FourCC = FourCC(*b"NNAM");
pub const SUB_MNAM: FourCC = FourCC(*b"MNAM");
pub const SUB_QOBJ: FourCC = FourCC(*b"QOBJ");
pub const SUB_NAM0: FourCC = FourCC(*b"NAM0");
pub const SUB_CTDA: FourCC = FourCC(*b"CTDA");
pub const SUB_SCTX: FourCC = FourCC(*b"SCTX");
pub const SUB_ONAM: FourCC = FourCC(*b"ONAM");
pub const SUB_PNAM: FourCC = FourCC(*b"PNAM");
pub const SUB_FNAM: FourCC = FourCC(*b"FNAM");
pub const SUB_WLST: FourCC = FourCC(*b"WLST");
pub const SUB_MICO: FourCC = FourCC(*b"MICO");
pub const SUB_RCLR: FourCC = FourCC(*b"RCLR");
pub const SUB_RPLI: FourCC = FourCC(*b"RPLI");
pub const SUB_RPLD: FourCC = FourCC(*b"RPLD");
pub const SUB_RDAT: FourCC = FourCC(*b"RDAT");
pub const SUB_RDOT: FourCC = FourCC(*b"RDOT");
pub const SUB_RDMP: FourCC = FourCC(*b"RDMP");
pub const SUB_RDGS: FourCC = FourCC(*b"RDGS");
pub const SUB_RDMD: FourCC = FourCC(*b"RDMD");
pub const SUB_RDMO: FourCC = FourCC(*b"RDMO");
pub const SUB_RDSD: FourCC = FourCC(*b"RDSD");
pub const SUB_RDWT: FourCC = FourCC(*b"RDWT");
pub const SUB_XCLR: FourCC = FourCC(*b"XCLR");
pub const SUB_XCWT: FourCC = FourCC(*b"XCWT");
pub const SUB_XCLW: FourCC = FourCC(*b"XCLW");
pub const SUB_XCCM: FourCC = FourCC(*b"XCCM");
pub const SUB_XCMO: FourCC = FourCC(*b"XCMO");
pub const SUB_XCAS: FourCC = FourCC(*b"XCAS");
/// WTHR image-space ref (phase 0 = sunrise); leading byte 0x00.
pub const SUB_IAD0: FourCC = FourCC([0, b'I', b'A', b'D']);
/// WTHR image-space ref (phase 1 = day); leading byte 0x01.
pub const SUB_IAD1: FourCC = FourCC([1, b'I', b'A', b'D']);
/// WTHR image-space ref (phase 2 = sunset); leading byte 0x02.
pub const SUB_IAD2: FourCC = FourCC([2, b'I', b'A', b'D']);
/// WTHR image-space ref (phase 3 = night); leading byte 0x03.
pub const SUB_IAD3: FourCC = FourCC([3, b'I', b'A', b'D']);

/// 32-bit オブジェクト一意識別子 (FormID)。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct FormId(pub u32);

impl fmt::Debug for FormId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FormId(0x{:08X})", self.0)
    }
}

impl fmt::Display for FormId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "0x{:08X}", self.0)
    }
}

impl From<u32> for FormId {
    fn from(val: u32) -> Self {
        FormId(val)
    }
}

/// オブジェクト境界ボックス (`OBND` サブレコード)。
/// 各軸の最小・最大整数座標を保持。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ObjectBounds {
    pub min: [i16; 3],
    pub max: [i16; 3],
}

