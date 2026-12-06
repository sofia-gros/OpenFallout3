//! ジオメトリモーファ更新タスクのプール・参照対管理と、
//! ライト色コントローラの下書き。

/// モーファタスクのフリープール。
#[derive(Clone, Debug, Default)]
pub struct MorpherPool {
    /// プール配列（先頭が次に払い出す要素）
    pub pool: Vec<i32>,
    /// 残数
    pub count: usize,
    /// 次回補充サイズ
    pub next_size: u32,
    /// 補充の基準サイズ
    pub base_size: u32,
}

impl MorpherPool {
    /// レジストリ初期化: 残数0、次回サイズを基準サイズへ戻す。
    pub fn reset_registry(&mut self) {
        self.count = 0;
        self.next_size = self.base_size;
    }

    /// タスクを1つ取り出す。空なら補充（名前つきシーム: refill が
    /// next_size 件を pool へ積む）し、次回サイズを2倍にする。
    /// 先頭を取り、末尾要素を先頭へ移して残数を減らす。
    pub fn pop(&mut self, mut refill: impl FnMut(u32, &mut Vec<i32>, &mut usize)) -> i32 {
        if self.count == 0 {
            refill(self.next_size, &mut self.pool, &mut self.count);
            self.next_size *= 2;
        }
        let task = self.pool[0];
        self.count -= 1;
        self.pool[0] = self.pool[self.count];
        task
    }

    /// 参照解放後の再登録: 一覧へ自分を追加する（重複時は既存位置）。
    pub fn re_register(&mut self, id: i32) {
        if !self.pool[..self.count].contains(&id) {
            if self.count < self.pool.len() {
                self.pool[self.count] = id;
            } else {
                self.pool.push(id);
            }
            self.count += 1;
        }
    }
}

/// 参照カウント付きスロット（減算で0になったら破棄対象）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RefSlot {
    /// 参照カウント
    pub count: i32,
    /// 破棄済みかどうか
    pub destroyed: bool,
}

/// 減算して0になったら破棄フラグを立てる。対象が無ければ何もしない。
pub fn release_slot(slot: Option<&mut RefSlot>) -> bool {
    if let Some(s) = slot {
        s.count -= 1;
        if s.count == 0 {
            s.destroyed = true;
            return true;
        }
    }
    false
}

/// 参照対の差替え: 各スロットについて、旧と異なるときだけ
/// 旧を解放（0で破棄）し、新へ差替えて新を加算する。
pub fn set_ref_pair(
    slots: &mut [Option<RefSlot>; 2],
    next: [Option<RefSlot>; 2],
    incref: &mut Vec<usize>,
) {
    for i in 0..2 {
        let previous = slots[i];
        if previous != next[i] {
            if let Some(mut p) = previous {
                release_slot(Some(&mut p));
                slots[i] = Some(p);
            }
            slots[i] = next[i];
            if next[i].is_some() {
                incref.push(i);
                if let Some(s) = slots[i].as_mut() {
                    s.count += 1;
                }
            }
        }
    }
}

/// 参照対の解放: 両スロットを解放し、0で破棄したら参照を消す。
/// 両方処理した後にプール再登録を行い true を返す流れの計算部。
pub fn release_ref_pair(slots: &mut [Option<RefSlot>; 2]) -> bool {
    for i in 0..2 {
        if let Some(mut s) = slots[i] {
            if release_slot(Some(&mut s)) {
                slots[i] = None;
            } else {
                slots[i] = Some(s);
            }
        }
    }
    true
}

/// 配列破棄の走査順: 末尾から先頭へ、要素サイズ20ずつ戻る。
pub fn destroy_scan_indices(count: i32) -> Vec<i32> {
    (0..count).rev().collect()
}

/// モーフ実行条件: 無効化フラグが無く、参照カウントが1より大きいこと。
pub fn should_morph(disabled: bool, ref_count: i32) -> bool {
    !disabled && ref_count > 1
}

/// ライト色取得: 対象ライトがあれば、フラグビット0で第1色/第2色を選び、
/// rgb を点へ書く。ライトが無ければ何も書かない。
pub fn get_light_color(
    light: Option<([f32; 3], [f32; 3])>,
    flags: u32,
    out: &mut [f32; 3],
) {
    if let Some((k1, k2)) = light {
        let color = if flags & 1 != 0 { k1 } else { k2 };
        out[0] = color[0];
        out[1] = color[1];
        out[2] = color[2];
    }
}

/// ライト種別名: バイトのビット0が立っていれば "Ambient"、無ければ "Diffuse"。
pub fn light_type_name(flag_byte: u8) -> &'static str {
    if flag_byte & 1 != 0 {
        "Ambient"
    } else {
        "Diffuse"
    }
}

/// 型階層走査: 対象が無ければ false、階層列に目標が含まれれば true。
pub fn rtti_chain_contains(chain: Option<&[usize]>, target: usize) -> bool {
    match chain {
        None => false,
        Some(c) => c.contains(&target),
    }
}

/// バージョン分岐: 指定バージョン以上なら早期終了する。
pub fn load_early_exit(version: u32) -> bool {
    version >= 0x0a01_0068
}

/// 複製ホスト生成の初期上書き: フラグを0で初期化した後に元フラグをコピーする。
pub fn clone_host_flags(source_flags: u32) -> u32 {
    source_flags
}

/// 複製ホストの確保サイズ。
pub fn clone_host_size() -> usize {
    0x3c
}

/// 読込みフラグ変換: 旧バージョンでは legacy フラグを >>5 & 0x3f、
/// それ以外はストリームから読んだ値をそのまま使う。
pub fn load_flags(version: u32, legacy_flags: u32, stream_flags: u32) -> u32 {
    if version < 0x0a00_0102 {
        (legacy_flags >> 5) & 0x3f
    } else {
        stream_flags
    }
}

/// 追加読込みが必要なバージョン条件。
pub fn load_needs_extra(version: u32) -> bool {
    version < 0x0a01_0068
}

/// 書込みサイズ: 固定で2。
pub fn write_size() -> usize {
    2
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pool_pop_and_reset() {
        let mut p = MorpherPool { pool: vec![10, 20, 30], count: 3, next_size: 4, base_size: 4 };
        let t = p.pop(|_, _, _| panic!("no refill"));
        assert_eq!(t, 10);
        assert_eq!(p.pool[0], 30);
        assert_eq!(p.count, 2);
        let mut empty = MorpherPool { pool: vec![], count: 0, next_size: 4, base_size: 4 };
        let t = empty.pop(|size, pool, count| {
            assert_eq!(size, 4);
            pool.push(99);
            *count = 1;
        });
        assert_eq!(t, 99);
        assert_eq!(empty.next_size, 8);
        empty.reset_registry();
        assert_eq!((empty.count, empty.next_size), (0, 4));
    }
    #[test]
    fn ref_pair() {
        let mut slots = [Some(RefSlot { count: 1, destroyed: false }), None];
        assert!(release_ref_pair(&mut slots));
        assert_eq!(slots[0], None);
        let mut slots2 = [Some(RefSlot { count: 2, destroyed: false }), None];
        let mut inc = Vec::new();
        set_ref_pair(&mut slots2, [Some(RefSlot { count: 0, destroyed: false }), None], &mut inc);
        assert_eq!(inc, vec![0]);
        assert_eq!(slots2[0].unwrap().count, 1);
    }
    #[test]
    fn light_and_load() {
        let mut out = [0.0; 3];
        get_light_color(Some(([1.0, 0.0, 0.0], [0.0, 1.0, 0.0])), 1, &mut out);
        assert_eq!(out, [1.0, 0.0, 0.0]);
        get_light_color(Some(([1.0, 0.0, 0.0], [0.0, 1.0, 0.0])), 0, &mut out);
        assert_eq!(out, [0.0, 1.0, 0.0]);
        assert_eq!(light_type_name(1), "Ambient");
        assert_eq!(light_type_name(0), "Diffuse");
        assert!(rtti_chain_contains(Some(&[1, 2, 3]), 2));
        assert!(!rtti_chain_contains(None, 2));
        assert_eq!(load_flags(0x0a00_0101, 0xff << 5, 7), 0x3f);
        assert_eq!(load_flags(0x0a00_0102, 0, 7), 7);
        assert!(should_morph(false, 2));
        assert!(!should_morph(false, 1));
        assert_eq!(destroy_scan_indices(3), vec![2, 1, 0]);
    }
}
