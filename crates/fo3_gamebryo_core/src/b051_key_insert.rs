//! キーフレーム配列の確保と挿入群の下書き。
//!
//! 要素配列の確保、各要素の読み込み、時刻位置へのキー挿入、
//! シーケンス管理からの取り除きを表す。

/// 要素を件数分確保する（既定値で埋める）。
pub fn allocate_elements<T: Clone>(count: usize, default: T) -> Vec<T> {
    vec![default; count]
}

/// 要素を件数分確保し、各要素へ読み込みシームを順に呼ぶ。
pub fn load_elements<T: Default>(count: usize, load_one: &mut dyn FnMut(&mut T)) -> Vec<T> {
    let mut items: Vec<T> = (0..count).map(|_| T::default()).collect();
    for item in items.iter_mut() {
        load_one(item);
    }
    items
}

/// 時刻キー。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimedKey<V> {
    /// 時刻。
    pub time: f32,
    /// 値。
    pub value: V,
}

/// キー配列へ時刻位置にキーを挿入する中核計算。
/// 挿入位置が見つからなければ false を返して何もしない。見つかれば
/// 新しい配列を作り、前半と後半を移し、サンプルシームで値を求めて置き、
/// 件数を増やし、後処理シームを呼んで true を返す。
pub fn insert_key<V: Clone>(
    keys: &mut Vec<TimedKey<V>>,
    time: f32,
    find_index: &dyn Fn(&[TimedKey<V>], f32) -> Option<usize>,
    sample: &dyn Fn(&[TimedKey<V>], f32) -> V,
    post_process: &mut dyn FnMut(&[TimedKey<V>]),
) -> bool {
    if let Some(insert_at) = find_index(keys, time) {
        let old = keys.clone();
        let mut new_keys: Vec<TimedKey<V>> = Vec::with_capacity(old.len() + 1);
        new_keys.extend_from_slice(&old[..insert_at]);
        let sampled = sample(&old, time);
        new_keys.push(TimedKey { time, value: sampled });
        if old.len() > insert_at {
            new_keys.extend_from_slice(&old[insert_at..]);
        }
        *keys = new_keys;
        post_process(keys);
        return true;
    }
    false
}

/// シーケンス管理の状態。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SequenceManager {
    /// シーケンス一覧（識別子）。
    pub sequences: Vec<u32>,
    /// 名前対応表（名前と識別子）。
    pub pointer_map: Vec<(String, u32)>,
    /// 再生中一覧。
    pub playing: Vec<u32>,
}

/// シーケンスを取り除く。見つかれば一覧から除き、対応表の最初の一致を消し、
/// 再生中からも除き、解放シームを呼び、所有者消去後の識別子を返す。
/// 見つからなければ 0 を返す。
pub fn remove_sequence(
    manager: &mut SequenceManager,
    target: u32,
    release: &mut dyn FnMut(u32),
    clear_owner: &mut dyn FnMut(u32),
) -> u32 {
    for ui in 0..manager.sequences.len() {
        let listed = manager.sequences[ui];
        if listed == target {
            manager.sequences.remove(ui);
            if let Some(pos) = manager.pointer_map.iter().position(|&(_, seq)| seq == target) {
                manager.pointer_map.remove(pos);
            }
            manager.playing.retain(|&seq| seq != target);
            release(listed);
            clear_owner(listed);
            return listed;
        }
    }
    0
}

#[cfg(test)]
#[path = "b051_key_insert_tests.rs"]
mod tests;
