//! REATK-R5: f3blk_00bc0000 系 4 行の下書き。
//! テーブル大域は読取専用テーブル (GLOBALS-SPEC の vtable 分類) で、
//! エントリ数の下限しか確定していないため、識別子としてアドレス値を保持し
//! 実テーブル参照は named seam とする。

/// 00bc6f80 が後段で指すテーブル (origin 0x00ea812c)。
pub const TABLE_BC6F80_A: usize = 0x00ea_812c;
/// 00bc6f80 が最終的に指すテーブル (origin 0x00ea8054)。
pub const TABLE_BC6F80_B: usize = 0x00ea_8054;
/// 00bceca0 が指すテーブル (origin 0x00ea8424)。
pub const TABLE_BCECA0: usize = 0x00ea_8424;
/// 00bd7cc0 が指すテーブル (origin 0x00ea8924)。
pub const TABLE_BD7CC0: usize = 0x00ea_8924;

/// 00bc6f80 の対象。
#[derive(Clone, Copy, Default)]
pub struct DestroyObj {
    /// テーブル識別子
    pub table: usize,
    /// 第1要素
    pub first: usize,
    /// 第2要素
    pub second: usize,
    /// 借用フラグ (真なら要素を解放しない)
    pub borrowed: bool,
}

/// 破棄 00bc6f80: テーブルを A に差し替え、借用でなければ 2 要素を順に
/// 解放 (seam) し、最後にテーブルを B に差し替える。
pub fn destroy_bc6f80(obj: &mut DestroyObj, release: &mut dyn FnMut(usize)) {
    obj.table = TABLE_BC6F80_A;
    if !obj.borrowed {
        release(obj.first);
        release(obj.second);
    }
    obj.table = TABLE_BC6F80_B;
}

/// 構築 00bceca0: テーブルを指してから初期化 (seam) を呼ぶ。
pub fn construct_bceca0(table: &mut usize, init: &mut dyn FnMut()) {
    *table = TABLE_BCECA0;
    init();
}

/// 構築 00bd7cc0: テーブルを指してから部材の初期化 (seam) を呼ぶ。
pub fn construct_bd7cc0(table: &mut usize, member_init: &mut dyn FnMut()) {
    *table = TABLE_BD7CC0;
    member_init();
}

/// 音声要素。
#[derive(Clone, Copy, Debug, Default)]
pub struct Sound {
    /// 音声ハッシュ
    pub hash: u32,
    /// 階層ハッシュ
    pub dir_hash: u32,
    /// 大きさ
    pub size: u32,
    /// フラグ
    pub flags: u32,
}

/// 音声キャッシュ (先頭が頭)。
#[derive(Clone, Debug, Default)]
pub struct AudioCache {
    /// 要素列
    pub sounds: Vec<Sound>,
    /// 合計大きさ
    pub total_size: u32,
}

/// 音声系大域群。
#[derive(Clone, Copy, Default)]
pub struct AudioGlobals {
    /// 有効フラグ (origin 0x011791a8)
    pub enabled: u8,
    /// 予算 (キロ単位、origin 0x011791b4)
    pub budget_k: u32,
    /// 収容上限 (キロ単位、origin 0x011791c0)
    pub limit_k: u32,
}

fn over_budget(c: &AudioCache, g: &AudioGlobals) -> bool {
    c.total_size > (g.budget_k << 10) && !c.sounds.is_empty()
}

/// キャッシュ登録 00bd3d60: ロック (seam: enter/leave の対) の中で行う。
/// 無効時は全要素を取り出して破棄 (seam) する。有効で、要素が上限以下かつ
/// フラグ 0x10000 が無ければ、ハッシュ重複を探し (あれば即座に戻る)、
/// 複製 (生成 seam + 複写 seam) に 0x8000 を立てて頭へ追加し、合計を
/// 加算 (フラグ 0x20000000 のときは加算しない) した後、予算超過の間
/// 尾を取り出して、除去条件 (両フラグ無し、または反復 30 超) なら
/// 合計から引いて破棄し、それ以外は頭へ戻す。
/// 一覧の両端の取り出し方向は named seam (list-ends) としてこの形に畳む。
#[allow(clippy::too_many_arguments)]
pub fn cache_sound_bd3d60(
    c: &mut AudioCache,
    g: &mut AudioGlobals,
    sound: Option<&Sound>,
    lock: &mut dyn FnMut(),
    delete: &mut dyn FnMut(Sound),
    create: &mut dyn FnMut() -> Sound,
    copy_from: &mut dyn FnMut(&mut Sound, &Sound),
) {
    lock(); // enter
    if g.enabled == 0 {
        if !c.sounds.is_empty() {
            while !c.sounds.is_empty() {
                let item = c.sounds.remove(0);
                delete(item);
            }
        }
    } else if let Some(s) = sound {
        if s.size <= (g.limit_k << 10) && s.flags & 0x10000 == 0 {
            for cached in &c.sounds {
                if s.hash == cached.hash {
                    lock(); // leave
                    return;
                }
            }
            let mut copy = create();
            copy.flags = s.flags;
            copy_from(&mut copy, s);
            copy.flags = s.flags | 0x8000;
            let copy_size = copy.size;
            c.sounds.insert(0, copy);
            if s.flags & 0x2000_0000 == 0 {
                c.total_size += copy_size;
            }
            let mut i: i32 = 0;
            while over_budget(c, g) {
                if let Some(item) = c.sounds.pop() {
                    let remove = ((item.flags & 0x2000_0000) == 0 && (item.flags & 0x20000) == 0) || i > 30;
                    if remove {
                        c.total_size -= item.size;
                        delete(item);
                    } else {
                        c.sounds.insert(0, item);
                    }
                }
                i += 1;
            }
            lock(); // leave
            return;
        }
    }
    lock(); // leave
}
