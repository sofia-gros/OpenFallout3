//! 生成コードのうち引数なし形（fn_0）を持つモジュールを、VA で引いて
//! 実働 Env の上で実行するための表（機械生成・分割 1/4）。

use fo3_generated::Env;

/// VA に対応する生成関数があれば実行し、実行したら true を返す。
pub fn exec(va: u32, env: &mut Env) -> bool {
    match va {
        0x004051a0 => { fo3_generated::m_004051a0::g004051a0_fn_0(env); true }
        0x00424300 => { let _ = fo3_generated::m_00424300::g00424300_fn_0(env); true }
        0x004302c0 => { let _ = fo3_generated::m_004302c0::g004302c0_fn_0(env); true }
        0x00432f50 => { let _ = fo3_generated::m_00432f50::g00432f50_fn_0(env); true }
        0x00432fe0 => { fo3_generated::m_00432fe0::g00432fe0_fn_0(env); true }
        0x0043b7a0 => { let _ = fo3_generated::m_0043b7a0::g0043b7a0_fn_0(env); true }
        0x0048f980 => { fo3_generated::m_0048f980::g0048f980_fn_0(env); true }
        0x004d7360 => { fo3_generated::m_004d7360::g004d7360_fn_0(env); true }
        0x004e21f0 => { let _ = fo3_generated::m_004e21f0::g004e21f0_fn_0(env); true }
        0x00512ba0 => { fo3_generated::m_00512ba0::g00512ba0_fn_0(env); true }
        0x005167b0 => { fo3_generated::m_005167b0::g005167b0_fn_0(env); true }
        0x005a26a0 => { fo3_generated::m_005a26a0::g005a26a0_fn_0(env); true }
        0x005af6d0 => { fo3_generated::m_005af6d0::g005af6d0_fn_0(env); true }
        0x005cc090 => { fo3_generated::m_005cc090::g005cc090_fn_0(env); true }
        0x005f1140 => { let _ = fo3_generated::m_005f1140::g005f1140_fn_0(env); true }
        0x00610520 => { fo3_generated::m_00610520::g00610520_fn_0(env); true }
        0x00614be0 => { fo3_generated::m_00614be0::g00614be0_fn_0(env); true }
        0x006191f0 => { let _ = fo3_generated::m_006191f0::g006191f0_fn_0(env); true }
        0x00619420 => { let _ = fo3_generated::m_00619420::g00619420_fn_0(env); true }
        0x00619e70 => { let _ = fo3_generated::m_00619e70::g00619e70_fn_0(env); true }
        0x00619e90 => { let _ = fo3_generated::m_00619e90::g00619e90_fn_0(env); true }
        0x00619ef0 => { let _ = fo3_generated::m_00619ef0::g00619ef0_fn_0(env); true }
        0x0061a050 => { let _ = fo3_generated::m_0061a050::g0061a050_fn_0(env); true }
        0x0061aad0 => { let _ = fo3_generated::m_0061aad0::g0061aad0_fn_0(env); true }
        0x0061aed0 => { fo3_generated::m_0061aed0::g0061aed0_fn_0(env); true }
        0x0061b960 => { let _ = fo3_generated::m_0061b960::g0061b960_fn_0(env); true }
        0x0061ddc0 => { let _ = fo3_generated::m_0061ddc0::g0061ddc0_fn_0(env); true }
        0x00637e80 => { let _ = fo3_generated::m_00637e80::g00637e80_fn_0(env); true }
        0x00683a60 => { let _ = fo3_generated::m_00683a60::g00683a60_fn_0(env); true }
        0x006c0da0 => { fo3_generated::m_006c0da0::g006c0da0_fn_0(env); true }
        0x006c7eb0 => { let _ = fo3_generated::m_006c7eb0::g006c7eb0_fn_0(env); true }
        0x006d0870 => { fo3_generated::m_006d0870::g006d0870_fn_0(env); true }
        0x006d5ea0 => { fo3_generated::m_006d5ea0::g006d5ea0_fn_0(env); true }
        0x006e2360 => { fo3_generated::m_006e2360::g006e2360_fn_0(env); true }
        0x006e4010 => { fo3_generated::m_006e4010::g006e4010_fn_0(env); true }
        0x00752160 => { let _ = fo3_generated::m_00752160::g00752160_fn_0(env); true }
        0x00829af0 => { let _ = fo3_generated::m_00829af0::g00829af0_fn_0(env); true }
        0x0083f550 => { let _ = fo3_generated::m_0083f550::g0083f550_fn_0(env); true }
        0x0083fcc0 => { let _ = fo3_generated::m_0083fcc0::g0083fcc0_fn_0(env); true }
        0x00846c00 => { let _ = fo3_generated::m_00846c00::g00846c00_fn_0(env); true }
        0x00849200 => { fo3_generated::m_00849200::g00849200_fn_0(env); true }
        0x0084bd30 => { fo3_generated::m_0084bd30::g0084bd30_fn_0(env); true }
        0x0085b610 => { fo3_generated::m_0085b610::g0085b610_fn_0(env); true }
        0x008608b0 => { fo3_generated::m_008608b0::g008608b0_fn_0(env); true }
        0x008647d0 => { let _ = fo3_generated::m_008647d0::g008647d0_fn_0(env); true }
        0x0086c170 => { fo3_generated::m_0086c170::g0086c170_fn_0(env); true }
        0x0088d370 => { let _ = fo3_generated::m_0088d370::g0088d370_fn_0(env); true }
        0x008bd530 => { let _ = fo3_generated::m_008bd530::g008bd530_fn_0(env); true }
        0x008c6d20 => { let _ = fo3_generated::m_008c6d20::g008c6d20_fn_0(env); true }
        0x008d1f60 => { let _ = fo3_generated::m_008d1f60::g008d1f60_fn_0(env); true }
        0x008e9170 => { fo3_generated::m_008e9170::g008e9170_fn_0(env); true }
        0x008f33c0 => { let _ = fo3_generated::m_008f33c0::g008f33c0_fn_0(env); true }
        0x0090f0a0 => { let _ = fo3_generated::m_0090f0a0::g0090f0a0_fn_0(env); true }
        0x00948240 => { let _ = fo3_generated::m_00948240::g00948240_fn_0(env); true }
        0x00948c60 => { let _ = fo3_generated::m_00948c60::g00948c60_fn_0(env); true }
        0x0094cea0 => { let _ = fo3_generated::m_0094cea0::g0094cea0_fn_0(env); true }
        0x0094d550 => { let _ = fo3_generated::m_0094d550::g0094d550_fn_0(env); true }
        0x0094ee20 => { let _ = fo3_generated::m_0094ee20::g0094ee20_fn_0(env); true }
        0x0094f1b0 => { let _ = fo3_generated::m_0094f1b0::g0094f1b0_fn_0(env); true }
        0x00a25d40 => { fo3_generated::m_00a25d40::g00a25d40_fn_0(env); true }
        0x00a28760 => { fo3_generated::m_00a28760::g00a28760_fn_0(env); true }
        0x00a28ab0 => { fo3_generated::m_00a28ab0::g00a28ab0_fn_0(env); true }
        0x00a2e9a0 => { fo3_generated::m_00a2e9a0::g00a2e9a0_fn_0(env); true }
        0x00a2ea20 => { fo3_generated::m_00a2ea20::g00a2ea20_fn_0(env); true }
        0x00a359d0 => { let _ = fo3_generated::m_00a359d0::g00a359d0_fn_0(env); true }
        0x00a47150 => { let _ = fo3_generated::m_00a47150::g00a47150_fn_0(env); true }
        0x00a58170 => { fo3_generated::m_00a58170::g00a58170_fn_0(env); true }
        0x00a5cf60 => { fo3_generated::m_00a5cf60::g00a5cf60_fn_0(env); true }
        0x00a6f390 => { fo3_generated::m_00a6f390::g00a6f390_fn_0(env); true }
        0x00a6f450 => { fo3_generated::m_00a6f450::g00a6f450_fn_0(env); true }
        0x00a6f4d0 => { fo3_generated::m_00a6f4d0::g00a6f4d0_fn_0(env); true }
        0x00a6f500 => { fo3_generated::m_00a6f500::g00a6f500_fn_0(env); true }
        0x00a81590 => { fo3_generated::m_00a81590::g00a81590_fn_0(env); true }
        0x00a819e0 => { fo3_generated::m_00a819e0::g00a819e0_fn_0(env); true }
        0x00a8f620 => { fo3_generated::m_00a8f620::g00a8f620_fn_0(env); true }
        0x00a90640 => { fo3_generated::m_00a90640::g00a90640_fn_0(env); true }
        0x00a98f60 => { fo3_generated::m_00a98f60::g00a98f60_fn_0(env); true }
        0x00a9a120 => { fo3_generated::m_00a9a120::g00a9a120_fn_0(env); true }
        0x00a9b8b0 => { fo3_generated::m_00a9b8b0::g00a9b8b0_fn_0(env); true }
        0x00a9f530 => { let _ = fo3_generated::m_00a9f530::g00a9f530_fn_0(env); true }
        0x00aa0c00 => { let _ = fo3_generated::m_00aa0c00::g00aa0c00_fn_0(env); true }
        0x00aa6130 => { fo3_generated::m_00aa6130::g00aa6130_fn_0(env); true }
        0x00aa7020 => { let _ = fo3_generated::m_00aa7020::g00aa7020_fn_0(env); true }
        0x00aaaf70 => { let _ = fo3_generated::m_00aaaf70::g00aaaf70_fn_0(env); true }
        0x00aab0e0 => { let _ = fo3_generated::m_00aab0e0::g00aab0e0_fn_0(env); true }
        0x00aab240 => { let _ = fo3_generated::m_00aab240::g00aab240_fn_0(env); true }
        0x00ab50a0 => { let _ = fo3_generated::m_00ab50a0::g00ab50a0_fn_0(env); true }
        0x00ab5f10 => { let _ = fo3_generated::m_00ab5f10::g00ab5f10_fn_0(env); true }
        0x00ab9e50 => { let _ = fo3_generated::m_00ab9e50::g00ab9e50_fn_0(env); true }
        0x00ad5a40 => { fo3_generated::m_00ad5a40::g00ad5a40_fn_0(env); true }
        0x00ada500 => { let _ = fo3_generated::m_00ada500::g00ada500_fn_0(env); true }
        0x00ade4a0 => { let _ = fo3_generated::m_00ade4a0::g00ade4a0_fn_0(env); true }
        0x00afb5f0 => { fo3_generated::m_00afb5f0::g00afb5f0_fn_0(env); true }
        0x00b27390 => { fo3_generated::m_00b27390::g00b27390_fn_0(env); true }
        0x00b429d0 => { fo3_generated::m_00b429d0::g00b429d0_fn_0(env); true }
        0x00b47cf0 => { fo3_generated::m_00b47cf0::g00b47cf0_fn_0(env); true }
        0x00b5a410 => { let _ = fo3_generated::m_00b5a410::g00b5a410_fn_0(env); true }
        0x00bb6030 => { let _ = fo3_generated::m_00bb6030::g00bb6030_fn_0(env); true }
        0x00bfc650 => { fo3_generated::m_00bfc650::g00bfc650_fn_0(env); true }
        0x00c1c2f0 => { let _ = fo3_generated::m_00c1c2f0::g00c1c2f0_fn_0(env); true }
        0x00c220c0 => { let _ = fo3_generated::m_00c220c0::g00c220c0_fn_0(env); true }
        0x00c24e90 => { let _ = fo3_generated::m_00c24e90::g00c24e90_fn_0(env); true }
        0x00c257c0 => { let _ = fo3_generated::m_00c257c0::g00c257c0_fn_0(env); true }
        0x00c281f0 => { let _ = fo3_generated::m_00c281f0::g00c281f0_fn_0(env); true }
        0x00c28b90 => { let _ = fo3_generated::m_00c28b90::g00c28b90_fn_0(env); true }
        0x00c29e50 => { let _ = fo3_generated::m_00c29e50::g00c29e50_fn_0(env); true }
        0x00c29e90 => { let _ = fo3_generated::m_00c29e90::g00c29e90_fn_0(env); true }
        0x00c29f90 => { let _ = fo3_generated::m_00c29f90::g00c29f90_fn_0(env); true }
        0x00c2a1a0 => { let _ = fo3_generated::m_00c2a1a0::g00c2a1a0_fn_0(env); true }
        0x00c2a8a0 => { let _ = fo3_generated::m_00c2a8a0::g00c2a8a0_fn_0(env); true }
        _ => false,
    }
}
