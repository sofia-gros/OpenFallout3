//! 色キー配列データと UV キーデータの下書き。
//!
//! 色データ: 派生値の再計算シーム、生成、等値比較（基底同一性→件数→型→
//! 要素サイズ→要素ごとの比較ディスパッチ）、キー差し替え、画面データ構築、
//! ストリーム読み込み、ビューア文字列。
//! UV データ: 4 系統（U/V オフセット、U/V タイリング）のキー集合を保持し、
//! 破棄は系統順に削除ディスパッチ、読み込みは系統ごとに件数→型→生成→
//! 充填→差し替えの順に行う。

use crate::b027_anim_common::{KeySet, ViewerStrings};

/// 色キーデータのモデル。
#[derive(Clone, Debug, PartialEq)]
pub struct ColorKeyData {
    /// キー集合（件数・配列有無・要求型・要素サイズ）。
    pub keys: KeySet,
    /// 基底同一性トークン（同一性チェックのシーム値）。
    pub identity: u64,
    /// 画面データ構築元の要素数。
    pub source_count: u32,
    /// 画面データ構築元の配列長。
    pub array_length: i32,
    /// 画面データ構築元のソース有無。
    pub has_source: bool,
}

impl Default for ColorKeyData {
    fn default() -> Self {
        Self { keys: KeySet::default(), identity: 0, source_count: 0, array_length: 0, has_source: false }
    }
}

impl ColorKeyData {
    /// 生成トレース: 確保成功で全フィールド 0 の個体を返す。
    pub fn create_object(alloc_ok: bool) -> Option<Self> {
        if alloc_ok { Some(Self::default()) } else { None }
    }

    /// 派生値再計算トレース: キー配列を取り出し、スロット状態更新シーム
    /// （チャンネル数 3・要求型・キー配列と件数は入出力）へ渡し、戻った
    /// 配列を保持し直す。
    pub fn fill_derived_values(
        &mut self,
        value1: f32,
        value2: f32,
        update_slots: &mut dyn FnMut(u32, u32, &mut bool, &mut u32, f32, f32),
    ) {
        let mut has_keys = self.keys.has_keys;
        update_slots(3, self.keys.request_type, &mut has_keys, &mut self.keys.num_keys, value1, value2);
        self.keys.has_keys = has_keys;
    }

    /// 等値比較トレース: 基底同一性→件数→要求型→要素サイズ→要素ごとの
    /// 比較ディスパッチ（型で引く）の順に短絡評価する。
    pub fn is_equal(
        &self,
        other: &Self,
        base_same: &mut dyn FnMut(&Self, &Self) -> bool,
        key_compare: &mut dyn FnMut(u32, usize, usize) -> bool,
    ) -> bool {
        if !base_same(self, other) {
            return false;
        }
        if self.keys.num_keys != other.keys.num_keys {
            return false;
        }
        if self.keys.request_type != other.keys.request_type {
            return false;
        }
        if self.keys.key_data_size != other.keys.key_data_size {
            return false;
        }
        for i in 0..self.keys.num_keys as usize {
            let offset = self.keys.key_data_size as usize * i;
            if !key_compare(self.keys.request_type, offset, offset) {
                return false;
            }
        }
        true
    }

    /// キー差し替えトレース（共通キー集合の差し替え規則を使う）。
    pub fn set_color_keys(&mut self, has_keys: bool, count: u32, key_type: u32, stride_table: &[u8], on_delete: &mut dyn FnMut(u32)) {
        self.keys.replace_keys(has_keys, count, key_type, stride_table, on_delete);
    }

    /// 画面データ構築トレース: 生成シーム→要素数が正なら構築シーム
    /// （チャンネル数 3）で 2 つの範囲値を得て設定シームへ渡す→結果へ代入。
    pub fn build_and_set_data(
        &mut self,
        first: f32,
        second: f32,
        create_data: &mut dyn FnMut() -> u64,
        build_data: &mut dyn FnMut(u32, i32, bool, u32, f32, f32, &mut i32, &mut i32),
        set_data: &mut dyn FnMut(u64, i32, i32, i32),
    ) -> u64 {
        let created = create_data();
        if self.source_count > 0 {
            let mut i_first = 0i32;
            let mut i_second = 0i32;
            build_data(3, self.array_length, self.has_source, self.source_count, first, second, &mut i_first, &mut i_second);
            set_data(created, i_first, i_second, self.array_length);
        }
        created
    }

    /// ストリーム読み込みトレース: 基底読み込みシーム→件数読み→件数が
    /// 正なら型読み→型別キー読み込みディスパッチシーム。
    pub fn load_from_stream(
        &mut self,
        base_load: &mut dyn FnMut(),
        read_count: &mut dyn FnMut() -> u32,
        read_type_and_keys: &mut dyn FnMut(u32) -> (u32, bool),
        key_load: &mut dyn FnMut(u32, bool, u32),
    ) {
        base_load();
        let count = read_count();
        if count > 0 {
            let (key_type, has_keys) = read_type_and_keys(count);
            key_load(key_type, has_keys, count);
            self.keys.num_keys = count;
            self.keys.request_type = key_type;
            self.keys.has_keys = has_keys;
        }
    }

    /// ビューア文字列トレース: 基底追記シーム→クラス名文字列→件数の書式化文字列。
    pub fn append_viewer_strings(&self, strings: &mut ViewerStrings, base_append: &mut dyn FnMut(&mut ViewerStrings), class_name: &str) {
        base_append(strings);
        strings.push(class_name.to_string());
        strings.push(format!("m_uiNumKeys = {}", self.keys.num_keys));
    }
}

/// UV キーデータのモデル（4 系統のキー集合＋系統ごとの要素サイズバイト）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UvKeyData {
    /// U オフセット系のキー集合。
    pub u_offset: KeySet,
    /// V オフセット系のキー集合。
    pub v_offset: KeySet,
    /// U タイリング系のキー集合。
    pub u_tiling: KeySet,
    /// V タイリング系のキー集合。
    pub v_tiling: KeySet,
    /// 系統ごとの要素サイズバイト（オフセット 0x48〜0x4B 相当）。
    pub key_size_bytes: [u8; 4],
}

impl UvKeyData {
    /// 破棄トレース: 4 系統を順に、配列があればその要求型で削除ディスパッチ
    /// シームを呼び、最後に基底の破棄シームへ進む。
    pub fn destroy(&mut self, on_delete: &mut dyn FnMut(u32), base_destroy: &mut dyn FnMut()) {
        for set in [&mut self.u_offset, &mut self.v_offset, &mut self.u_tiling, &mut self.v_tiling] {
            if set.has_keys {
                on_delete(set.request_type);
                set.has_keys = false;
            }
        }
        base_destroy();
    }

    /// 系統 1 件分の読み込みトレース: 件数読み→正なら型読み→要素サイズを
    /// 型別サイズ表から記録→生成シーム→充填シーム→差し替えシーム。
    fn load_one_set(
        set: &mut KeySet,
        size_byte: &mut u8,
        read_count: &mut dyn FnMut() -> u32,
        read_type: &mut dyn FnMut() -> u32,
        size_table: &[u8],
        create_keys: &mut dyn FnMut(u32, u32) -> bool,
        fill_keys: &mut dyn FnMut(bool, u32, u8),
        replace: &mut dyn FnMut(&mut KeySet, bool, u32, u32),
    ) {
        let count = read_count();
        if count > 0 {
            let key_type = read_type();
            *size_byte = size_table[key_type as usize];
            let created = create_keys(key_type, count);
            fill_keys(created, count, *size_byte);
            replace(set, created, count, key_type);
        }
    }

    /// 全系統の読み込みトレース: 基底読み込みシームの後に、U オフセット→
    /// V オフセット→U タイリング→V タイリングの順に系統読み込みを行う。
    #[allow(clippy::too_many_arguments)]
    pub fn load_binary(
        &mut self,
        base_load: &mut dyn FnMut(),
        read_count: &mut dyn FnMut() -> u32,
        read_type: &mut dyn FnMut() -> u32,
        size_table: &[u8],
        create_keys: &mut dyn FnMut(u32, u32) -> bool,
        fill_keys: &mut dyn FnMut(bool, u32, u8),
        replace: &mut dyn FnMut(&mut KeySet, bool, u32, u32),
    ) {
        base_load();
        let sets: [&mut KeySet; 4] = [&mut self.u_offset, &mut self.v_offset, &mut self.u_tiling, &mut self.v_tiling];
        let mut sizes = self.key_size_bytes;
        for (set, size) in sets.into_iter().zip(sizes.iter_mut()) {
            Self::load_one_set(set, size, read_count, read_type, size_table, create_keys, fill_keys, replace);
        }
        self.key_size_bytes = sizes;
    }

    /// 保存側トレース: 基底保存シームの後に、系統ごとに件数を書き、正なら
    /// ストライドを書いて型別保存ディスパッチシームを呼ぶ。
    pub fn save_binary(
        &self,
        base_save: &mut dyn FnMut(),
        write_value: &mut dyn FnMut(u32),
        key_save: &mut dyn FnMut(u32, bool, u32),
    ) {
        base_save();
        for set in [&self.u_offset, &self.v_offset, &self.u_tiling, &self.v_tiling] {
            write_value(set.num_keys);
            if set.num_keys > 0 {
                write_value(set.key_data_size as u32);
                key_save(set.key_data_size as u32, set.has_keys, set.num_keys);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_is_equal_short_circuits_on_count() {
        let a = ColorKeyData::default();
        let mut b = ColorKeyData::default();
        b.keys.num_keys = 3;
        let mut compared = 0;
        let eq = a.is_equal(&b, &mut |_, _| true, &mut |_, _, _| { compared += 1; true });
        assert!(!eq);
        assert_eq!(compared, 0);
    }

    #[test]
    fn color_is_equal_compares_each_key_by_stride() {
        let mut a = ColorKeyData::default();
        a.keys = KeySet { num_keys: 2, has_keys: true, request_type: 1, key_data_size: 12 };
        let b = a.clone();
        let mut offsets = Vec::new();
        let eq = a.is_equal(&b, &mut |_, _| true, &mut |_, off, _| { offsets.push(off); true });
        assert!(eq);
        assert_eq!(offsets, vec![0, 12]);
    }

    #[test]
    fn uv_destroy_deletes_in_set_order() {
        let mut data = UvKeyData::default();
        data.u_offset = KeySet { num_keys: 1, has_keys: true, request_type: 2, key_data_size: 8 };
        data.v_tiling = KeySet { num_keys: 1, has_keys: true, request_type: 5, key_data_size: 8 };
        let order = std::cell::RefCell::new(Vec::new());
        data.destroy(&mut |t| order.borrow_mut().push(t), &mut || order.borrow_mut().push(99));
        assert_eq!(*order.borrow(), vec![2, 5, 99]);
    }

    #[test]
    fn uv_load_skips_empty_sets() {
        let mut data = UvKeyData::default();
        let counts = [0u32, 2, 0, 0];
        let mut idx = 0;
        let mut created = Vec::new();
        data.load_binary(
            &mut || {},
            &mut || { let c = counts[idx]; idx += 1; c },
            &mut || 1,
            &[8, 12],
            &mut |t, n| { created.push((t, n)); true },
            &mut |_, _, _| {},
            &mut |set, has, n, t| { set.has_keys = has; set.num_keys = n; set.request_type = t; },
        );
        assert_eq!(created, vec![(1, 2)]);
        assert_eq!(data.v_offset.num_keys, 2);
        assert_eq!(data.key_size_bytes[1], 12);
    }
}
