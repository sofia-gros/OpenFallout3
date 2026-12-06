//! d14: 管理オブジェクト生成の下書き。
//! 根拠: 原典本体 0x00438510 の計算トレース。

/// q オブジェクトモデル。
#[derive(Clone, Copy)]
pub struct QObj {
    /// (+0x28) の先の (+0x1c) 値。
    pub sub28: Option<u32>,
    /// (+0x20) の先の呼び出し結果。
    pub val20: Option<u32>,
}

/// 生成パラメータ。
pub struct CtorParams {
    pub p1: u32,
    pub p2: u32,
    pub p3: i32,
    pub p4: Option<QObj>,
    pub p5: i32,
}

/// コピー元大域のシーム値。
pub struct CtorSources {
    /// 二乗される浮動小数ソース。
    pub squared_source: f32,
    /// 5 フィールドへ同じく入るソース。
    pub one_source: f32,
    /// 小規模数大域。
    pub count_small: u32,
    pub interior_count: u32,
    pub exterior_cap: u32,
    pub grids: u32,
    pub caf0: u32,
    /// (コピー先アドレス, 値) の順序付きコピー列シーム。
    pub values: Vec<(u32, u32)>,
    /// 浮動小数フィールドのソース。
    pub float_source: f32,
    /// バイトフィールドのソース。
    pub byte_source: u8,
}

/// コピー先大域のモデル。
#[derive(Default)]
pub struct CtorGlobals {
    /// バイト大域（1 が入る）。
    pub byte_set: u8,
    /// 適用されたコピー列（順序保持）。
    pub copies: Vec<(u32, u32)>,
    /// 二乗先フィールド。
    pub squared: f32,
    /// 共有ソースが入った 5 フィールドの値。
    pub one_value: f32,
    /// ゼロ化された浮動小数フィールド。
    pub zero_field: f32,
    /// 浮動小数フィールド。
    pub float_field: f32,
    /// バイトコピー先。
    pub byte_copy: u8,
    pub interior_count: u32,
    pub exterior_cap: u32,
    pub caf0: u32,
    /// 関数ポインタ大域。
    pub fn_ptr: u32,
}

/// 生成シーム。
pub struct CtorSeams {
    /// 仮想テーブル id シーム。
    pub vtable_id: u32,
    /// 関数ポインタ値シーム。
    pub fn_ptr_value: u32,
    /// 確保シーム（タグは生成型の識別子）。
    pub alloc: Box<dyn FnMut(&str) -> u32>,
}

/// 生成される管理オブジェクトモデル。
pub struct TesManager {
    pub vtable: u32,
    pub unk08: u32,
    pub slot38: Vec<Option<u32>>,
    pub slot3c: Vec<Option<u32>>,
    pub f24: i32,
    pub f28: i32,
    pub f2c: i32,
    pub f30: i32,
    pub f48: i32,
    pub f4c: i32,
    pub f44: u32,
    pub f40: u32,
    pub parent: u32,
    pub der: u32,
    pub f10: i32,
    pub f14: i32,
    pub f68: u32,
    pub f1c: u32,
    pub f20: u32,
    pub f7d: u8,
    pub f88: u32,
    pub fb0: u32,
    pub fb4: u8,
    pub f60: u32,
    pub f51: u8,
    pub f52: u8,
    pub fb5: u8,
    pub fbc: u32,
    pub sky: u32,
    pub f5c: u32,
}

/// 0x00438510: 管理オブジェクトを生成する。
/// 注: コピー列の途中のバリアは原典では特定コピーの間に置かれる。
/// モデルではコピー列の適用後に記録する。
pub fn tes_manager_new(
    params: &CtorParams,
    sources: &CtorSources,
    globals: &mut CtorGlobals,
    seams: &mut CtorSeams,
    events: &mut Vec<String>,
) -> TesManager {
    events.push("guard:10".to_string());
    globals.byte_set = 1;
    events.push("call:0056c210".to_string());
    for (dst, value) in &sources.values {
        globals.copies.push((*dst, *value));
        events.push(format!("copy:{dst:x}"));
    }
    events.push("barrier".to_string());
    globals.squared = sources.squared_source * sources.squared_source;
    globals.one_value = sources.one_source;
    globals.zero_field = 0.0;
    globals.float_field = sources.float_source;
    globals.byte_copy = sources.byte_source;
    let unk08 = (seams.alloc)("0047bab0");
    events.push("alloc:0047bab0".to_string());
    events.push("v01".to_string());
    events.push("guard:18".to_string());
    events.push("call:004c1cf0".to_string());
    let _g1 = (seams.alloc)("00aa5000");
    events.push("alloc:00aa5000".to_string());
    let _g2 = (seams.alloc)("00432800");
    events.push("alloc:00432800".to_string());
    events.push("guard_end:18".to_string());
    if sources.count_small > 1 {
        let _g3 = (seams.alloc)("00aa9df0");
        events.push("alloc:00aa9df0".to_string());
    }
    let _mgr = (seams.alloc)("00444db0");
    events.push("alloc:00444db0".to_string());
    events.push(format!("init_mgr:{}", params.p1 as i32));
    let _sky_mgr = (seams.alloc)("006dda40");
    events.push("alloc:006dda40".to_string());
    events.push("call:006cfe80".to_string());
    events.push("call:006d4660".to_string());
    let mut exterior_cap = sources.exterior_cap;
    let min_cap = (sources.grids + 2) * sources.grids + 1;
    if exterior_cap < min_cap {
        exterior_cap = min_cap;
    }
    globals.exterior_cap = exterior_cap;
    let mut interior_count = sources.interior_count;
    if interior_count < 1 {
        interior_count = 1;
    }
    globals.interior_count = interior_count;
    let slot38 = vec![None; interior_count as usize];
    let slot3c = vec![None; exterior_cap as usize];
    let der = (seams.alloc)("der_b0");
    events.push("alloc:der_b0".to_string());
    if params.p2 != 0 {
        events.push("parent_v55".to_string());
    }
    let (f1c, f20) = match &params.p4 {
        Some(q) => (q.sub28.unwrap_or(0), q.val20.unwrap_or(0)),
        None => (0, 0),
    };
    let mut caf0 = sources.caf0;
    let sq = sources.grids * sources.grids;
    if caf0 < sq {
        caf0 = sq;
    }
    globals.caf0 = caf0;
    globals.fn_ptr = seams.fn_ptr_value;
    let sky = (seams.alloc)("0056d7f0");
    events.push("alloc:0056d7f0".to_string());
    TesManager {
        vtable: seams.vtable_id,
        unk08,
        slot38,
        slot3c,
        f24: i32::MAX,
        f28: i32::MAX,
        f2c: i32::MAX,
        f30: i32::MAX,
        f48: i32::MAX,
        f4c: i32::MAX,
        f44: 0,
        f40: 0,
        parent: params.p2,
        der,
        f10: params.p3,
        f14: params.p5,
        f68: params.p4.map(|_| 1).unwrap_or(0),
        f1c,
        f20,
        f7d: 0,
        f88: 0,
        fb0: 0,
        fb4: 1,
        f60: 0,
        f51: 0,
        f52: 0,
        fb5: 1,
        fbc: 0,
        sky,
        f5c: 0,
    }
}

#[cfg(test)]
#[path = "d14_tests.rs"]
mod tests;
