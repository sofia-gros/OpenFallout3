//! 小物ユーティリティ群（文字列比較の二段判定、遅延生成される単例レジストリ、
//! フラグ付け替え、オン／オフ切替の委譲）の下書き。
//!
//! 外部オブジェクトへの呼び出しは名前つきシーム（クロージャ引数）として表し、
//! 呼び出し順序と副作用の順序はトレースどおりに再現する。

/// 固定長テーブル項目。要素数とバッファ確保バイト数、ゼロ初期化済みバッファ、
/// 書き込み可否フラグを保持する。
#[derive(Debug, Clone, PartialEq)]
pub struct FixedTableEntry {
    /// 要素数。
    pub count: usize,
    /// 確保されたバッファ（要素数×4 バイト、ゼロ初期化）。
    pub buffer: Vec<u32>,
    /// 書き込み可フラグ（第1テーブルは真、第2テーブルは偽）。
    pub writable: bool,
}

impl FixedTableEntry {
    /// 要素数から項目を作る。バッファは要素数×4 バイトを確保しゼロで埋める。
    pub fn new(count: usize) -> Self {
        Self {
            count,
            buffer: vec![0; count],
            writable: false,
        }
    }
}

/// レジストリ本体。第1フィールドは 0 で初期化され、続いて要素数 0x3b の
/// テーブル（書き込み可）と要素数 0x25 のテーブル（書き込み不可）が作られる。
#[derive(Debug, Clone, PartialEq)]
pub struct TwinRegistry {
    /// 先頭フィールド（0 初期化）。
    pub head_value: u32,
    /// 要素数 0x3b のテーブル。
    pub table_a: FixedTableEntry,
    /// 要素数 0x25 のテーブル。
    pub table_b: FixedTableEntry,
}

impl TwinRegistry {
    /// レジストリを構築する。テーブルの生成順は A（0x3b・書き込み可）→
    /// B（0x25・書き込み不可）。
    pub fn new() -> Self {
        let mut a = FixedTableEntry::new(0x3b);
        a.writable = true;
        let b = FixedTableEntry::new(0x25);
        Self {
            head_value: 0,
            table_a: a,
            table_b: b,
        }
    }
}

impl Default for TwinRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// 単例レジストリの保持場所。未生成なら生成シーム経由で作り、2つの保持場所へ
/// 同じ参照（ここでは所有の移管として値）を格納する。生成済みなら何もしない。
/// 生成後に保持場所が空ならエラー通知シームを呼ぶ。
pub fn ensure_registry(
    slot_main: &mut Option<TwinRegistry>,
    slot_mirror_nonempty: bool,
    allocate: impl FnOnce() -> Option<TwinRegistry>,
    on_missing: impl FnOnce(),
) {
    if slot_main.is_none() {
        let created = allocate();
        *slot_main = created;
    }
    if !slot_mirror_nonempty && slot_main.is_none() {
        on_missing();
    }
}

/// 二段文字列比較。第1段が偽ならその結果をそのまま返し、第1段が真のときだけ
/// オフセット 0x14 以降の部分に対する第2段比較の結果を返す。
pub fn compare_two_stage(
    first: impl FnOnce() -> bool,
    second: impl FnOnce() -> bool,
) -> bool {
    let r = first();
    if !r {
        return r;
    }
    second()
}

/// オン／オフ切替の委譲。対象が存在し、その実体が得られた場合だけ、
/// オフ（真値でない）なら無効化シーム、オンなら有効化シームを呼ぶ。
pub fn apply_on_off<T>(
    target: Option<T>,
    resolve: impl FnOnce(T) -> Option<()>,
    flag_on: bool,
    disable: impl FnOnce(),
    enable: impl FnOnce(),
) {
    if let Some(t) = target {
        if resolve(t).is_some() {
            if !flag_on {
                disable();
            } else {
                enable();
            }
        }
    }
}

/// フラグビット 0x40 の付け替え。所有者から実体が得られた場合だけ、
/// 条件が真ならビットを立て、偽なら落とす。
pub fn apply_flag_bit(current_flags: u32, owner_present: bool, resolved: bool, condition: bool) -> u32 {
    let mut flags = current_flags;
    if owner_present && resolved {
        if condition {
            flags |= 0x40;
        } else {
            flags &= !0x40u32;
        }
    }
    flags
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_tables() {
        let r = TwinRegistry::new();
        assert_eq!(r.head_value, 0);
        assert_eq!(r.table_a.count, 0x3b);
        assert_eq!(r.table_a.buffer.len(), 0x3b);
        assert!(r.table_a.buffer.iter().all(|&v| v == 0));
        assert!(r.table_a.writable);
        assert_eq!(r.table_b.count, 0x25);
        assert!(!r.table_b.writable);
    }

    #[test]
    fn two_stage_short_circuits() {
        let mut second_called = false;
        let r = compare_two_stage(
            || false,
            || {
                second_called = true;
                true
            },
        );
        assert!(!r);
        assert!(!second_called);
        assert!(compare_two_stage(|| true, || true));
        assert!(!compare_two_stage(|| true, || false));
    }

    #[test]
    fn flag_bit_toggle() {
        assert_eq!(apply_flag_bit(0, true, true, true), 0x40);
        assert_eq!(apply_flag_bit(0x7f, true, true, false), 0x3f);
        assert_eq!(apply_flag_bit(0x7f, false, true, false), 0x7f);
        assert_eq!(apply_flag_bit(0x7f, true, false, true), 0x7f);
    }
}
