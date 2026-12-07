//! 配列・文字列の小演算。正典根拠: f3blk_00660000_o2.cpp
//! 00664660 (15343-15390), 006669f0 (16012-16041), 00668580 (34967-34984),
//! 006686f0 (349-388), 00662bc0 (3751-3760), 00668e40 (340-348)。

/// (キー, 値) ペアの動的配列。正典 00664660 の対象型。
pub struct PairArray {
    /// 要素列。
    pub data: Vec<(i32, i32)>,
    /// 容量 (要素数とは別に正典が保持する)。
    pub capacity: u32,
    /// シーム呼出の記録。
    pub log: Vec<String>,
}

impl PairArray {
    /// 正典 00664660: 要素を 1 つ除去する。縮小判定は flag の内側でのみ
    /// 行われ、flag=false では決して縮小しない。縮小時は新バッファへ
    /// 先行コピー (index 要素) → 要素解体 → 後方コピー (size - 1 要素、
    /// 開始は index+1) の順で、正典のコピー呼出の引数をそのまま使う
    /// (バイナリ 0x664710-0x664724: 件数は size から 1 を引いて渡される)。
    /// 後方コピーは論理末尾を越えた確保スロットにも書き込むが、その
    /// 領域は新しい論理サイズ (size-1) の外であり観測可能な要素列は
    /// 「除去後の列」と一致する。コピー呼出は log に
    /// copy:書込先オフセット:読出元オフセット:要素数 で記録する。
    pub fn remove_at(&mut self, index: u32, flag: bool) {
        let size = self.data.len() as u32;
        let mut shrink = false;
        if flag {
            let cap = self.capacity;
            if cap > 0x400 {
                if size <= cap - 0x800 {
                    shrink = true;
                }
            } else if size <= cap >> 2 {
                shrink = true;
            }
        }
        let idx = index as usize;
        if shrink {
            let cap = self.capacity;
            let newcap = if cap > 0x800 { cap - 0x400 } else { cap >> 1 };
            self.log.push(format!("alloc:{}", newcap));
            let mut newdata: Vec<(i32, i32)> = Vec::new();
            // 先行コピー: index 要素。
            self.log.push(format!("copy:0:0:{}", index));
            newdata.extend_from_slice(&self.data[..idx]);
            // 要素の解体 (2 回のコピーの間に行われる)。
            self.log.push("destroy_one".into());
            // 後方コピー: 正典どおり (size - 1) 要素を index+1 から取る。
            // 確保範囲での切り詰めはしない。論理範囲を越える読出は
            // 確保スロットのモデル値 (0,0) で表す。
            let back = (size - 1) as usize;
            self.log.push(format!("copy:{}:{}:{}", idx, idx + 1, back));
            for k in 0..back {
                newdata.push(self.data.get(idx + 1 + k).copied().unwrap_or((0, 0)));
            }
            self.log.push("free_old_data".into());
            // 論理サイズは size-1 (正典の末尾の size-- と対応)。
            newdata.truncate((size - 1) as usize);
            self.data = newdata;
            self.capacity = newcap;
        } else {
            self.log.push("destroy_one".into());
            // 非縮小時の後方コピーは (size - index - 1) 要素。
            self.log.push(format!("copy:{}:{}:{}", idx, idx + 1, size - index - 1));
            self.data.remove(idx);
        }
    }

    /// 正典 006669f0: 配列の破棄。条件は旧データポインタの有無であり、
    /// サイズ 0 でもデータが確保済みなら要素消去+データ解放+全 0 化が
    /// 行われる。flags の bit0 があれば所有者自身も解放する。
    pub fn destroy_array(&mut self, has_data: bool, flags: u8, owner_log: &mut Vec<String>) {
        if has_data {
            owner_log.push(format!("destroy_elements:{}", self.data.len()));
            owner_log.push("free_data".into());
            self.data.clear();
            self.capacity = 0;
        }
        if flags & 1 != 0 {
            owner_log.push("free_self".into());
        }
    }
}

/// バッファを持つ所有者。正典 00668580 の対象型。
pub struct BufferOwner {
    /// バッファがあるか (解放呼出はこの有無に依存しない)。
    pub buffer: Option<Vec<u8>>,
    /// シーム呼出の記録。
    pub log: Vec<String>,
}

impl BufferOwner {
    /// 正典 00668580: バッファ解放を無条件に呼び (内部でヒープ解放を
    /// 実行)、バッファを 0 化する。空でも呼出は 1 回行われる。
    pub fn destruct_free_buffer(&mut self) {
        self.log.push("free_buffer".into());
        self.buffer = None;
    }
}

/// 全項目配列の大域モデル。正典 006686f0 の対象。
pub struct ItemArrayGlobal {
    /// 項目列 (None は空き)。
    pub items: Vec<Option<i32>>,
    /// 配列自体があるか。
    pub has_array: bool,
    /// 容量。
    pub capacity: u32,
    /// 現在項目の識別子 (末尾で 0 になる)。
    pub current: u32,
    /// シーム呼出の記録。
    pub log: Vec<String>,
}

impl ItemArrayGlobal {
    /// 正典 006686f0: 各項目があれば項目破棄+解放、配列があれば解放して
    /// ポインタ/容量/件数を 0 化し、さらに現在項目も 0 にする。
    pub fn destroy_item_array(&mut self) {
        for item in self.items.iter() {
            if let Some(id) = item {
                self.log.push(format!("destruct_item:{}", id));
                self.log.push(format!("deallocate_item:{}", id));
            }
        }
        if self.has_array {
            self.log.push("free_array".into());
            self.has_array = false;
            self.items.clear();
            self.capacity = 0;
        }
        self.current = 0;
    }
}

/// 文字列スロット表。正典 00662bc0 の対象。
pub struct StringSlots {
    /// スロット列。
    pub slots: Vec<String>,
    /// 次インデックスを返すシームの結果列 (テスト用に差し替え可能)。
    pub next_index: usize,
}

impl StringSlots {
    /// 正典 00662bc0: index を取得し、buffer[index] へ value 文字列を
    /// 代入して index を返す。value は引数として保持される。
    pub fn append_string_slot(&mut self, value: &str) -> usize {
        let index = self.next_index;
        if self.slots.len() <= index {
            self.slots.resize(index + 1, String::new());
        }
        self.slots[index] = value.to_string();
        index
    }
}

/// 正典 00668e40: 部分文字列。count は残り長へ切り詰められる
/// (標準文字列コンストラクタの意味論)。offset が長さを超える場合は
/// 正典が例外を投げる経路であり、ここでは panic で表す。
pub fn string_sub(bytes: &[u8], offset: usize, count: usize) -> Vec<u8> {
    assert!(offset <= bytes.len(), "offset out of range");
    let remaining = bytes.len() - offset;
    let n = count.min(remaining);
    bytes[offset..offset + n].to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remove_at_no_shrink_without_flag() {
        let mut a = PairArray { data: vec![(1, 1), (2, 2), (3, 3)], capacity: 16, log: Vec::new() };
        a.remove_at(0, false);
        assert_eq!(a.data, vec![(2, 2), (3, 3)]);
        assert_eq!(a.capacity, 16);
    }

    #[test]
    fn remove_at_shrink_with_flag() {
        let mut a = PairArray { data: vec![(1, 1), (2, 2), (3, 3)], capacity: 16, log: Vec::new() };
        a.remove_at(0, true);
        assert_eq!(a.capacity, 8);
        assert_eq!(a.data.len(), 2);
    }

    #[test]
    fn remove_at_shrink_back_copy_count_is_size_minus_one() {
        // 正典の後方コピー要素数は (size-1)=4 で、確保範囲で切り詰めた
        // (size-index-1)=2 ではない。呼出記録で引数そのものを確認する。
        let mut a = PairArray {
            data: vec![(1, 1), (2, 2), (3, 3), (4, 4), (5, 5)],
            capacity: 32,
            log: Vec::new(),
        };
        a.remove_at(2, true);
        assert!(a.log.contains(&"copy:2:3:4".to_string()));
        assert_eq!(a.data, vec![(1, 1), (2, 2), (4, 4), (5, 5)]);
        assert_eq!(a.capacity, 16);
    }

    #[test]
    fn destroy_array_uses_pointer_presence() {
        let mut a = PairArray { data: Vec::new(), capacity: 64, log: Vec::new() };
        let mut log = Vec::new();
        a.destroy_array(true, 0, &mut log);
        assert_eq!(log, vec!["destroy_elements:0", "free_data"]);
        assert_eq!(a.capacity, 0);
    }

    #[test]
    fn free_buffer_unconditional() {
        let mut o = BufferOwner { buffer: None, log: Vec::new() };
        o.destruct_free_buffer();
        assert_eq!(o.log, vec!["free_buffer"]);
    }

    #[test]
    fn string_sub_clamps_count() {
        assert_eq!(string_sub(b"hello", 3, 100), b"lo".to_vec());
        assert_eq!(string_sub(b"hello", 0, 2), b"he".to_vec());
    }

    #[test]
    fn append_slot_stores_value() {
        let mut s = StringSlots { slots: Vec::new(), next_index: 2 };
        assert_eq!(s.append_string_slot("abc"), 2);
        assert_eq!(s.slots[2], "abc");
    }
}
