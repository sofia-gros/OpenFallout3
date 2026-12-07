//! 3 次元位置補間器の補助操作（範囲生成・複製・破棄・フィールド追加）の下書き。

use std::collections::BTreeMap;

use super::b058_point3_interp::{Point3Interpolator, PosData};

/// 範囲補間器の生成: 空の補間器を作るシーム→位置データがあれば範囲抽出
/// シーム→参照付け替え→最終キー 0→抽出データの参照を 1 減らす。
pub fn create_range_interpolator(
    source: &Point3Interpolator,
    start: f32,
    end: f32,
    make_blank: &dyn Fn(f32, f32) -> Point3Interpolator,
    extract_range: &dyn Fn(&PosData, f32, f32) -> Option<PosData>,
) -> Point3Interpolator {
    let mut result = make_blank(start, end);
    if let Some(data) = &source.pos_data {
        let extracted = extract_range(data, start, end);
        // 付け替え: 旧データがあれば解放し、新データがあれば参照を増やす。
        if let Some(old) = result.pos_data.take() {
            old.ref_obj.borrow_mut().dec_ref();
        }
        if let Some(ex) = &extracted {
            ex.ref_obj.borrow_mut().inc_ref();
        }
        result.pos_data = extracted;
        result.last_key_index = 0;
        if let Some(ex) = &result.pos_data {
            ex.ref_obj.borrow_mut().dec_ref();
        }
    }
    result
}

/// 複製先へのコピー: 基底コピーシームの後、現在値・変換データ・最終キーを移す。
pub fn clone_to(
    source: &Point3Interpolator,
    dest: &mut Point3Interpolator,
    copy_base: &dyn Fn(&Point3Interpolator, &mut Point3Interpolator),
) {
    copy_base(source, dest);
    dest.value = source.value;
    dest.pos_data = source.pos_data.clone();
    dest.last_key_index = source.last_key_index;
}

/// 既定の補間器を新規生成する（ファクトリ）。
pub fn create_point3_interpolator() -> Point3Interpolator {
    Point3Interpolator::default()
}

/// 破棄結果の記録。
#[derive(Debug, Default, PartialEq)]
pub struct DestroyOutcome {
    /// 基底破棄シームが呼ばれたか。
    pub base_destroyed: bool,
    /// メモリ解放が行われたか。
    pub deleted: bool,
    /// 解放サイズ。
    pub delete_size: usize,
}

/// 破壊的デストラクタ: 位置データの参照を減らし、基底破棄シームを呼び、
/// フラグの bit0 が立っていればサイズ 0x20 で解放する。
pub fn destroying_delete(
    interp: &mut Point3Interpolator,
    flags: u32,
    destroy_base: &mut dyn FnMut(),
) -> DestroyOutcome {
    if let Some(data) = &interp.pos_data {
        data.ref_obj.borrow_mut().dec_ref();
    }
    destroy_base();
    let mut out = DestroyOutcome { base_destroyed: true, ..Default::default() };
    if flags & 1 != 0 {
        out.deleted = true;
        out.delete_size = 0x20;
    }
    out
}

/// 複製: 新規生成シームの後、メンバコピーシームで移す。
pub fn clone_with_process(
    source: &Point3Interpolator,
    copy_member: &dyn Fn(&Point3Interpolator, &mut Point3Interpolator),
) -> Point3Interpolator {
    let mut clone = Point3Interpolator::default();
    copy_member(source, &mut clone);
    clone
}

/// 文字列一覧（容量・件数・増加分を持つ）。
#[derive(Debug, Default)]
pub struct StrList {
    /// 容量。
    pub cap: u16,
    /// 件数。
    pub count: u16,
    /// 増加分。
    pub grow_by: u16,
    /// 要素。
    pub items: Vec<u32>,
    /// 拡張が呼ばれたときの新しい容量の記録。
    pub grow_calls: Vec<u32>,
}

impl StrList {
    /// 1 件追加する。容量不足なら count + grow_by まで拡張する。
    pub fn append(&mut self, value: u32) {
        let count = self.count;
        if count >= self.cap {
            let new_cap = count as u32 + self.grow_by as u32;
            self.grow_calls.push(new_cap);
            self.cap = new_cap as u16;
        }
        if (count as usize) < self.items.len() {
            self.items[count as usize] = value;
        } else {
            self.items.push(value);
        }
        self.count += 1;
    }
}

/// フィールド一覧への追加: 基底シームの後、グローバル由来の値、
/// 現在値フィールドの識別子、位置データフィールドの識別子の順に追加する。
pub fn append_point3_fields(
    list: &mut StrList,
    base_append: &mut dyn FnMut(&mut StrList),
    global_value: &dyn Fn() -> u32,
    field_id: &dyn Fn(&str) -> u32,
    named_value: &dyn Fn(&str, u32) -> u32,
    stored_data_id: u32,
    field_ids: &mut BTreeMap<String, u32>,
) {
    base_append(list);
    let v = global_value();
    list.append(v);
    let v = field_id("m_kPoint3Value");
    field_ids.insert("m_kPoint3Value".to_string(), v);
    list.append(v);
    let v = named_value("m_spPoint3Data", stored_data_id);
    list.append(v);
}

