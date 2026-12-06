//! B100 共通基盤: 名前つきフィールドでアクセスされる反射オブジェクトのモデル。
//! 台帳トレースの FUN_0093d600 系アクセサ（名前でメンバーを引く）を再現する。
//! - `FUN_0093d6e0` = i32 スロット（int/short/enum を格納）
//! - `FUN_0093d710` / `FUN_0093d690` = i8 スロット（char/bool）
//! - `FUN_0093d6a0` = f32 スロット、`FUN_0093d720` = Vec4、`FUN_0093d750` = 回転(12要素)
//! - `FUN_0093d740` = 変換(16要素)、`FUN_0093d670` = ポインタ/ハンドル、`FUN_0093d680` = 文字列
//! - `FUN_0093d640` = 有効性確認（メンバーが存在すれば真）
//! - `FUN_0093d660` / `FUN_0093d650` = 配列・生データへの参照
//! メンバーが存在しない場合の元実装の挙動は未定義寄りであり、本下書きでは
//! 読み出しは既定値 0、書き込みはスロット生成として扱う（シームとして明示）。

use std::collections::BTreeMap;

/// 1スロット分の値。
#[derive(Clone, Debug, PartialEq)]
pub enum Slot {
    /// i32 スロット。
    I32(i32),
    /// i8 スロット。
    I8(i8),
    /// f32 スロット。
    F32(f32),
    /// Vec4 / 平行移動。
    V4([f32; 4]),
    /// 回転行列 3x3（パディング込み12要素）。
    M12([f32; 12]),
    /// 変換行列（16要素）。
    M16([f32; 16]),
    /// ポインタまたは整数ハンドル。
    Ptr(i64),
    /// 文字列。
    Text(String),
    /// i32 配列。
    I32s(Vec<i32>),
    /// i16 配列。
    I16s(Vec<i16>),
    /// f32 配列。
    F32s(Vec<f32>),
    /// 生バイト列。
    Bytes(Vec<u8>),
    /// Vec4 配列（`FUN_0093d720(i)` の要素アクセス用）。
    V4s(Vec<[f32; 4]>),
    /// 子オブジェクト（`FUN_0093d7a0` のサブメンバー参照）。
    Obj(Box<ReflObj>),
}

impl Default for Slot {
    fn default() -> Self {
        Slot::I32(0)
    }
}

/// 名前つきフィールドの集合。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReflObj {
    /// フィールド名からスロットへの対応。
    pub fields: BTreeMap<String, Slot>,
}

impl ReflObj {
    /// 空のオブジェクトを作る。
    pub fn new() -> Self {
        Self::default()
    }

    /// メンバーが存在するか（`FUN_0093d640` の有効性）。
    pub fn valid(&self, name: &str) -> bool {
        self.fields.contains_key(name)
    }

    /// i32 スロットを読む（無ければ 0）。
    pub fn get_i32(&self, name: &str) -> i32 {
        match self.fields.get(name) {
            Some(Slot::I32(v)) => *v,
            Some(Slot::I8(v)) => *v as i32,
            _ => 0,
        }
    }

    /// i32 スロットへ書く。
    pub fn set_i32(&mut self, name: &str, v: i32) {
        self.fields.insert(name.to_string(), Slot::I32(v));
    }

    /// i8 スロットを読む（無ければ 0）。
    pub fn get_i8(&self, name: &str) -> i8 {
        match self.fields.get(name) {
            Some(Slot::I8(v)) => *v,
            Some(Slot::I32(v)) => *v as i8,
            _ => 0,
        }
    }

    /// i8 スロットへ書く。
    pub fn set_i8(&mut self, name: &str, v: i8) {
        self.fields.insert(name.to_string(), Slot::I8(v));
    }

    /// f32 スロットを読む（無ければ 0.0）。
    pub fn get_f32(&self, name: &str) -> f32 {
        match self.fields.get(name) {
            Some(Slot::F32(v)) => *v,
            _ => 0.0,
        }
    }

    /// f32 スロットへ書く。
    pub fn set_f32(&mut self, name: &str, v: f32) {
        self.fields.insert(name.to_string(), Slot::F32(v));
    }

    /// Vec4 スロットを読む（無ければ 0）。
    pub fn get_v4(&self, name: &str) -> [f32; 4] {
        match self.fields.get(name) {
            Some(Slot::V4(v)) => *v,
            _ => [0.0; 4],
        }
    }

    /// Vec4 スロットへ書く。
    pub fn set_v4(&mut self, name: &str, v: [f32; 4]) {
        self.fields.insert(name.to_string(), Slot::V4(v));
    }

    /// 回転（12要素）を読む。
    pub fn get_m12(&self, name: &str) -> [f32; 12] {
        match self.fields.get(name) {
            Some(Slot::M12(v)) => *v,
            _ => [0.0; 12],
        }
    }

    /// 回転（12要素）へ書く。
    pub fn set_m12(&mut self, name: &str, v: [f32; 12]) {
        self.fields.insert(name.to_string(), Slot::M12(v));
    }

    /// 変換（16要素）を読む。
    pub fn get_m16(&self, name: &str) -> [f32; 16] {
        match self.fields.get(name) {
            Some(Slot::M16(v)) => *v,
            _ => [0.0; 16],
        }
    }

    /// 変換（16要素）へ書く。
    pub fn set_m16(&mut self, name: &str, v: [f32; 16]) {
        self.fields.insert(name.to_string(), Slot::M16(v));
    }

    /// ポインタ/ハンドルを読む（無ければ 0）。
    pub fn get_ptr(&self, name: &str) -> i64 {
        match self.fields.get(name) {
            Some(Slot::Ptr(v)) => *v,
            Some(Slot::I32(v)) => *v as i64,
            _ => 0,
        }
    }

    /// ポインタ/ハンドルへ書く。
    pub fn set_ptr(&mut self, name: &str, v: i64) {
        self.fields.insert(name.to_string(), Slot::Ptr(v));
    }

    /// 文字列を読む（無ければ空）。
    pub fn get_text(&self, name: &str) -> String {
        match self.fields.get(name) {
            Some(Slot::Text(v)) => v.clone(),
            _ => String::new(),
        }
    }

    /// 文字列へ書く。
    pub fn set_text(&mut self, name: &str, v: &str) {
        self.fields.insert(name.to_string(), Slot::Text(v.to_string()));
    }

    /// i32 配列を読む（無ければ空）。
    pub fn get_i32s(&self, name: &str) -> Vec<i32> {
        match self.fields.get(name) {
            Some(Slot::I32s(v)) => v.clone(),
            _ => Vec::new(),
        }
    }

    /// i32 配列へ書く。
    pub fn set_i32s(&mut self, name: &str, v: Vec<i32>) {
        self.fields.insert(name.to_string(), Slot::I32s(v));
    }

    /// i16 配列を読む（無ければ空）。
    pub fn get_i16s(&self, name: &str) -> Vec<i16> {
        match self.fields.get(name) {
            Some(Slot::I16s(v)) => v.clone(),
            _ => Vec::new(),
        }
    }

    /// i16 配列へ書く。
    pub fn set_i16s(&mut self, name: &str, v: Vec<i16>) {
        self.fields.insert(name.to_string(), Slot::I16s(v));
    }

    /// f32 配列を読む（無ければ空）。
    pub fn get_f32s(&self, name: &str) -> Vec<f32> {
        match self.fields.get(name) {
            Some(Slot::F32s(v)) => v.clone(),
            _ => Vec::new(),
        }
    }

    /// f32 配列へ書く。
    pub fn set_f32s(&mut self, name: &str, v: Vec<f32>) {
        self.fields.insert(name.to_string(), Slot::F32s(v));
    }

    /// 生バイト列を読む（無ければ空）。
    pub fn get_bytes(&self, name: &str) -> Vec<u8> {
        match self.fields.get(name) {
            Some(Slot::Bytes(v)) => v.clone(),
            _ => Vec::new(),
        }
    }

    /// 生バイト列へ書く。
    pub fn set_bytes(&mut self, name: &str, v: Vec<u8>) {
        self.fields.insert(name.to_string(), Slot::Bytes(v));
    }

    /// Vec4 配列へ書く。
    pub fn set_v4s(&mut self, name: &str, v: Vec<[f32; 4]>) {
        self.fields.insert(name.to_string(), Slot::V4s(v));
    }

    /// Vec4 配列の要素を読む（無ければ 0）。
    pub fn get_v4_at(&self, name: &str, idx: usize) -> [f32; 4] {
        match self.fields.get(name) {
            Some(Slot::V4s(v)) => v.get(idx).copied().unwrap_or([0.0; 4]),
            Some(Slot::V4(v)) if idx == 0 => *v,
            _ => [0.0; 4],
        }
    }

    /// f32 配列の要素を読む（無ければ 0.0）。
    pub fn get_f32_at(&self, name: &str, idx: usize) -> f32 {
        match self.fields.get(name) {
            Some(Slot::F32s(v)) => v.get(idx).copied().unwrap_or(0.0),
            Some(Slot::F32(v)) if idx == 0 => *v,
            _ => 0.0,
        }
    }

    /// 子オブジェクトを可変参照で得る（無ければ生成する）。
    pub fn sub_mut(&mut self, name: &str) -> &mut ReflObj {
        let slot = self
            .fields
            .entry(name.to_string())
            .or_insert_with(|| Slot::Obj(Box::new(ReflObj::new())));
        match slot {
            Slot::Obj(o) => o,
            _ => panic!("sub object slot type mismatch"),
        }
    }

    /// 子オブジェクトを読む（無ければ None）。
    pub fn sub(&self, name: &str) -> Option<&ReflObj> {
        match self.fields.get(name) {
            Some(Slot::Obj(o)) => Some(o),
            _ => None,
        }
    }
}

/// 型IDの遅延解決キャッシュ。初期値 -1 のときだけ解決シームを呼ぶ。
/// 元実装の `if (cached == -1) cached = resolve(name)` パターンの再現。
pub fn lazy_type_id(cache: &mut i32, resolve: &mut dyn FnMut(&str) -> i32, name: &str) -> i32 {
    if *cache == -1 {
        *cache = resolve(name);
    }
    *cache
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_roundtrip_and_validity() {
        let mut o = ReflObj::new();
        assert!(!o.valid("type"));
        o.set_i32("type", 7);
        assert!(o.valid("type"));
        assert_eq!(o.get_i32("type"), 7);
        assert_eq!(o.get_i32("missing"), 0);
        o.set_f32("x", 2.5);
        assert_eq!(o.get_f32("x"), 2.5);
        o.set_v4("v", [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(o.get_v4("v"), [1.0, 2.0, 3.0, 4.0]);
        o.sub_mut("child").set_i8("flag", -3);
        assert_eq!(o.sub("child").unwrap().get_i8("flag"), -3);
    }

    #[test]
    fn lazy_id_resolves_once() {
        let mut cache = -1i32;
        let mut calls = 0;
        {
            let mut res = |_: &str| {
                calls += 1;
                42
            };
            assert_eq!(lazy_type_id(&mut cache, &mut res, "TYPE_X"), 42);
            assert_eq!(lazy_type_id(&mut cache, &mut res, "TYPE_X"), 42);
        }
        assert_eq!(calls, 1);
    }
}
