//! REATK-R3: 原典ファイル f3blk_007a0000 系の5行の下書き。
//! 根拠: f3_decomp の各本体。依存先は named seam（クロージャ）。

/// コピー元/先オブジェクト。f3 は本体がコピーしないフィールド。
#[derive(Clone, Debug)]
pub struct CopyObj {
    /// フラグ0
    pub f0: bool,
    /// フラグ1
    pub f1: bool,
    /// フィールド2
    pub f2: u8,
    /// フィールド3（コピー対象外）
    pub f3: u8,
    /// フィールド4
    pub f4: i32,
    /// 3要素組（オフセット8）
    pub f8: (i32, i32, i32),
    /// サブオブジェクト（オフセット0x14、コピーは seam）
    pub f14: [i32; 21],
    /// フィールド 0x68
    pub f68: u32,
    /// フィールド 0x6c
    pub f6c: u32,
    /// 短整数3要素組（オフセット0x70）
    pub f70: (i16, i16, i16),
}

/// オブジェクトコピー: 本体の代入順どおり f0,f1,f2,f4,f8 を写し、
/// サブオブジェクトのコピー（seam、現代化層）を呼び、
/// 続いて f68,f6c,f70 を写す。f3 は写さない。
pub fn copy_obj_7aba(dst: &mut CopyObj, src: &CopyObj, copy_sub: &mut dyn FnMut(&[i32; 21], &mut [i32; 21])) {
    dst.f0 = src.f0;
    dst.f1 = src.f1;
    dst.f2 = src.f2;
    dst.f4 = src.f4;
    dst.f8 = src.f8;
    copy_sub(&src.f14, &mut dst.f14);
    dst.f68 = src.f68;
    dst.f6c = src.f6c;
    dst.f70 = src.f70;
}

/// ゲート判定オブジェクト。
#[derive(Clone, Copy)]
pub struct GateObj {
    /// 比較される値（オフセット8）
    pub threshold: f32,
    /// 変換へ渡すコード（オフセット0xc1）
    pub code: u8,
    /// 調整値（オフセット0xc4）
    pub adjust: f32,
    /// 接続先ノードのゲート値（オフセット0xc0、0なら不成立）
    pub node_gate: i32,
}

/// ゲート判定: ゲート値が 0 なら false。変換（seam、移植済み）結果が
/// 正なら調整値を引き、threshold < 結果 を返す。
pub fn is_below_7ac9(obj: &GateObj, convert: &mut dyn FnMut(u8) -> f32) -> bool {
    if obj.node_gate == 0 {
        return false;
    }
    let mut value = convert(obj.code);
    if value > 0.0 {
        value -= obj.adjust;
    }
    obj.threshold < value
}

/// 要素コピー（要素サイズ 0x14）: 件数 0 なら何もしない。
/// dest < src なら前方向、dest > src なら後方向に、
/// 要素コピー（seam、現代化層のメモリコピー）を繰り返す。
/// dest == src なら何もしない。
///
/// # Safety
/// dest/src は count 要素分（各 0x14 バイト）の有効な領域を指すこと。
pub unsafe fn copy_elements_7acb(
    dest: *mut u8,
    src: *const u8,
    count: u32,
    copy_one: &mut dyn FnMut(*mut u8, *const u8),
) {
    if count == 0 {
        return;
    }
    if dest < src as *mut u8 {
        let mut i: u32 = 0;
        while i < count {
            copy_one(dest.add((i * 0x14) as usize), src.add((i * 0x14) as usize));
            i += 1;
        }
    } else if dest > src as *mut u8 {
        let mut i: i32 = count as i32 - 1;
        while i >= 0 {
            copy_one(dest.add((i as u32 * 0x14) as usize), src.add((i as u32 * 0x14) as usize));
            i -= 1;
        }
    }
}

/// 構築元レコード（0x50 バイトの塊＋3つの値）。
pub struct Record672 {
    /// 塊
    pub block: [u8; 0x50],
    /// 第1値
    pub first: u32,
    /// 第2値
    pub second: u32,
    /// 第3値
    pub third: u32,
}

/// 構築先クラス（同じ形）。
pub struct Class672 {
    /// 塊
    pub block: [u8; 0x50],
    /// 第1値
    pub first: u32,
    /// 第2値
    pub second: u32,
    /// 第3値
    pub third: u32,
}

/// 構築: 塊をコピー（seam、現代化層のメモリコピー）し、
/// 第1〜第3値を代入して、自分自身へのポインタを返す。
pub fn construct_7bb3(
    dest: &mut Class672,
    src: &Record672,
    copy_block: &mut dyn FnMut(&mut [u8; 0x50], &[u8; 0x50]),
) -> *const Class672 {
    copy_block(&mut dest.block, &src.block);
    dest.first = src.first;
    dest.second = src.second;
    dest.third = src.third;
    dest as *const Class672
}

/// 参照スロット（対象は識別番号でモデル化）。
pub struct RefSlot {
    /// 現在の対象
    pub current: Option<usize>,
}

/// 参照の設定: 現在と異なれば、旧対象の解放（seam、現代化層）を呼び、
/// 新対象を入れ、非ヌルならその参照カウントを1増やす。
pub fn set_ref_7bc2(
    slot: &mut RefSlot,
    incoming: Option<usize>,
    counts: &mut [i64],
    release: &mut dyn FnMut(usize),
) {
    if slot.current != incoming {
        if let Some(old) = slot.current {
            release(old);
        }
        slot.current = incoming;
        if let Some(id) = incoming {
            counts[id] += 1;
        }
    }
}
