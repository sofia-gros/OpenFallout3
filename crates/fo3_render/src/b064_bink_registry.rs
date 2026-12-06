//! 動画再生まわりの名前登録表と値リセッタの下書き。

/// 値設定とリセット：値を保持し、カウンタを 0 にし、コールバックを
/// 呼んでからコールバック保持を消す。
pub struct ValueResetter {
    /// 保持値。
    pub value: i32,
    /// カウンタ。
    pub counter: i32,
    /// コールバックの有無。
    pub has_callback: bool,
}

impl ValueResetter {
    /// 設定手順を実行する。
    pub fn set_and_reset(&mut self, value: i32, callback: &mut dyn FnMut()) {
        self.value = value;
        self.counter = 0;
        if self.has_callback {
            callback();
        }
        self.has_callback = false;
    }
}

/// 名前登録表への追加（部分着地）。
///
/// 元文字列シームから得た文字列を複製シームで複製し、
/// テーブルシームへキーと共に登録する。
pub fn register_name(
    key: i32,
    value: i32,
    source: &mut dyn FnMut(i32) -> String,
    duplicate: &mut dyn FnMut(&str) -> String,
    add_or_update: &mut dyn FnMut(i32, String),
) {
    let raw = source(value);
    let copied = duplicate(&raw);
    add_or_update(key, copied);
}

/// キーで名前を引く：表にあれば出力バッファ（260 文字）へ複写して
/// true、無ければ false を返す。
pub fn get_name_by_key(table: &dyn Fn(u32) -> Option<String>, key: u32, out: &mut String) -> bool {
    match table(key) {
        Some(name) => {
            out.clear();
            out.push_str(&name.chars().take(259).collect::<String>());
            true
        }
        None => false,
    }
}

/// ハッシュテーブルの要素。
#[derive(Debug, Clone)]
pub struct HashItem<K: Clone> {
    /// キー。
    pub key: K,
    /// 値。
    pub value: u32,
    /// 次要素へのインデックス。
    pub next: Option<usize>,
}

/// 追加・更新テーブル（部分着地：チェーン走査と挿入順序）。
#[derive(Debug)]
pub struct AddOrUpdateTable<K: Clone + PartialEq> {
    /// バケット列（要素プールへのインデックス）。
    pub buckets: Vec<Option<usize>>,
    /// 要素プール。
    pub items: Vec<HashItem<K>>,
    /// 要素総数。
    pub count: usize,
    /// 既存キーの置換を許可するか（置換禁止フラグの反転）。
    pub allow_replace_key: bool,
}

impl<K: Clone + PartialEq> AddOrUpdateTable<K> {
    /// キーを探して値だけを更新するか、先頭へ新規要素を挿入する。
    /// 既存キー発見時は、置換許可があればキーも差し替えて値を更新する。
    pub fn add_or_update(&mut self, key: K, value: u32, hash: &dyn Fn(&K) -> usize) {
        let idx = hash(&key) % self.buckets.len();
        let mut cur = self.buckets[idx];
        while let Some(i) = cur {
            if self.items[i].key == key {
                if self.allow_replace_key {
                    self.items[i].key = key;
                }
                self.items[i].value = value;
                return;
            }
            cur = self.items[i].next;
        }
        let new_item = HashItem { key, value, next: self.buckets[idx] };
        self.items.push(new_item);
        self.buckets[idx] = Some(self.items.len() - 1);
        self.count += 1;
    }
}


/// 再生更新の制御（部分着地）。
///
/// 検証シームが偽なら false。一時停止でなければ、待機シームが
/// 偽のときにフレームデコードを行い（成功時はデコード数と通知を
/// 更新し、次フレームへ進める）、待機中で状態が 2 でなければ
/// 待機して true を返す。描画シーム群を順に呼び、最終フレームへ
/// 達していてループしない場合は false、そうでなければ true。
#[allow(clippy::too_many_arguments)]
pub fn update_playback_control(
    validate: &mut dyn FnMut() -> bool,
    paused: bool,
    waiting: bool,
    state_is_two: bool,
    decode: &mut dyn FnMut() -> bool,
    sleep: &mut dyn FnMut(),
    draw: &mut dyn FnMut(),
    frame: &mut u32,
    total_frames: u32,
    looping: bool,
) -> bool {
    if !validate() {
        return false;
    }
    if !paused {
        if !waiting {
            if decode() {
                *frame += 1;
            }
            *frame += 0;
        } else if !state_is_two {
            sleep();
            return true;
        }
    }
    draw();
    if *frame >= total_frames && !looping {
        return false;
    }
    true
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_add_or_update() {
        let mut t = AddOrUpdateTable { buckets: vec![None; 4], items: Vec::new(), count: 0, allow_replace_key: true };
        t.add_or_update(9i32, 1, &|k| *k as usize);
        t.add_or_update(9i32, 2, &|k| *k as usize);
        assert_eq!(t.count, 1);
        assert_eq!(t.items[0].value, 2);
    }
}
