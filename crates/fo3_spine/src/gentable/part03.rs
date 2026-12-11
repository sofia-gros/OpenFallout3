//! 生成コードのうち引数なし形（fn_0）を持つモジュールを、VA で引いて
//! 実働 Env の上で実行するための表（機械生成・分割 4/4）。

use fo3_generated::Env;

/// VA に対応する生成関数があれば実行し、実行したら true を返す。
pub fn exec(va: u32, env: &mut Env) -> bool {
    match va {
        0x00d850a0 => { fo3_generated::m_00d850a0::g00d850a0_fn_0(env); true }
        0x00d850d0 => { fo3_generated::m_00d850d0::g00d850d0_fn_0(env); true }
        0x00d85110 => { fo3_generated::m_00d85110::g00d85110_fn_0(env); true }
        0x00d86100 => { fo3_generated::m_00d86100::g00d86100_fn_0(env); true }
        0x00d86220 => { fo3_generated::m_00d86220::g00d86220_fn_0(env); true }
        0x00de43e0 => { let _ = fo3_generated::m_00de43e0::g00de43e0_fn_0(env); true }
        0x00dffaf0 => { let _ = fo3_generated::m_00dffaf0::g00dffaf0_fn_0(env); true }
        0x00e2ba90 => { fo3_generated::m_00e2ba90::g00e2ba90_fn_0(env); true }
        0x00eacd20 => { let _ = fo3_generated::m_00eacd20::g00eacd20_fn_0(env); true }
        0x00ee8990 => { let _ = fo3_generated::m_00ee8990::g00ee8990_fn_0(env); true }
        _ => false,
    }
}
