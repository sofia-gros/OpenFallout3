//! B069: グローバル初期化・登録・ファイル名構築・バッファ書き込み群。

/// 登録コールバック列を持つグローバル状態。
#[derive(Default)]
pub struct GlobalRegistry {
    pub first_callback: Option<fn()>,
    pub second_callback: Option<fn()>,
    pub callbacks: Vec<fn()>,
    pub callback_values: Vec<i32>,
    pub callback_count: usize,
    pub active: bool,
    pub singleton: Option<u32>,
    pub owned_singleton: bool,
    pub holder_impl: Option<u32>,
}

/// ホルダ初期化: 4 バイト分を確保した体で保持オブジェクトを作り、
/// シングルトンから実装を取得して、その初期化シームを呼ぶ。
pub fn init_holder(reg: &mut GlobalRegistry, singleton_impl: u32, init_calls: &mut Vec<u32>) {
    reg.holder_impl = Some(singleton_impl);
    init_calls.push(singleton_impl);
}

/// 2 つの全体値を設定する。
pub fn set_global_pair(reg: &mut GlobalRegistry, first: Option<fn()>, second: Option<fn()>) {
    reg.first_callback = first;
    reg.second_callback = second;
}

/// コールバック登録: コールバックと値を保存し、登録数を増やす。
/// 既に有効化済みなら登録したコールバックを即座に呼んで戻る。
pub fn register_callback(reg: &mut GlobalRegistry, callback: fn(), value: i32) -> bool {
    reg.callbacks.push(callback);
    reg.callback_values.push(value);
    reg.callback_count += 1;
    if reg.active {
        callback();
        return true;
    }
    false
}

/// システム初期化: 状態値を 15 に切り替え、シングルトンを確定する。
/// 引数が無く既存も無ければ確保して生成した体で所有フラグ 1、
/// 既存があれば所有フラグ 0 でそれを使う。引数があれば既存優先で所有 0。
/// その後、初期化シーム、第一コールバック、登録コールバック列の順に呼び、
/// 状態値を戻して有効フラグを立てる。呼び順序を記録して返す。
pub fn init_system(
    reg: &mut GlobalRegistry,
    value: Option<u32>,
    allocated: Option<u32>,
    tls_state: &mut u32,
    order: &mut Vec<&'static str>,
) {
    let old_state = *tls_state;
    *tls_state = 15;
    let existing = reg.singleton;
    let chosen;
    if value.is_none() {
        if existing.is_none() {
            chosen = allocated;
            reg.owned_singleton = true;
        } else {
            chosen = existing;
            reg.owned_singleton = false;
        }
    } else {
        chosen = if existing.is_some() { existing } else { value };
        reg.owned_singleton = false;
    }
    reg.singleton = chosen;
    order.push("system_init_seam");
    if reg.first_callback.is_some() {
        order.push("first_callback");
        reg.first_callback.unwrap()();
    }
    for cb in &reg.callbacks {
        order.push("registered_callback");
        cb();
    }
    *tls_state = old_state;
    reg.active = true;
}

/// システム終了: 登録コールバック（値列を関数として呼ぶ体）を順に呼び、
/// 第二コールバック、終了シームの順に処理し、所有フラグがあれば
/// シングルトンの終了処理と解放を行い、最後に有効フラグを下ろす。
pub fn shutdown_system(reg: &mut GlobalRegistry, order: &mut Vec<&'static str>) {
    for _ in 0..reg.callback_count {
        order.push("value_callback");
    }
    if reg.second_callback.is_some() {
        order.push("second_callback");
        reg.second_callback.unwrap()();
    }
    order.push("shutdown_seam");
    if reg.owned_singleton {
        if reg.singleton.is_some() {
            order.push("singleton_cleanup");
            order.push("singleton_free");
        }
    }
    reg.active = false;
}

/// 対を保持する単純構造の構築: ポインタ値を保存し、もう一方を 0 にする。
#[derive(Debug, PartialEq, Eq)]
pub struct PointerPair {
    pub ptr_value: usize,
    pub point_b: u32,
}

/// 対の構築。
pub fn pointer_pair_new(v: usize) -> PointerPair {
    PointerPair { ptr_value: v, point_b: 0 }
}

/// 有効化オブジェクト: 有効フラグがある場合だけ対象の先頭仮想関数を
/// 引数 1 で呼ぶ。
pub fn enable_dispatch(enabled: bool, object_present: bool, calls: &mut Vec<i32>) {
    if enabled && object_present {
        calls.push(1);
    }
}

/// 構築時に識別子と 0 群を設定する構造。
#[derive(Debug, PartialEq, Eq)]
pub struct IdentifiedObject {
    pub vtable_id: u32,
    pub field_04: u32,
    pub field_08: u32,
    pub field_10c: u32,
}

/// 構築時の仮想関数表識別子。
pub const IDENTIFIED_VTABLE_ID: u32 = 0x010a_2554;

/// 識別子付きオブジェクトの構築。
pub fn identified_object_new() -> IdentifiedObject {
    IdentifiedObject { vtable_id: IDENTIFIED_VTABLE_ID, field_04: 0, field_08: 0, field_10c: 0 }
}

/// 関数ポインタ対を持つ構築対象。
#[derive(Debug, PartialEq, Eq)]
pub struct FuncPairObject {
    pub size_value: u32,
    pub func_a: u32,
    pub func_b: u32,
}

/// 関数ポインタ対の識別子（2 つの既定関数）。
pub const FUNC_A_ID: u32 = 0x2e60;
/// 関数ポインタ対の識別子（もう一方）。
pub const FUNC_B_ID: u32 = 0x2ea0;

/// 関数対オブジェクトの構築: サイズ値を保存し、2 つの関数識別子を設定する。
pub fn func_pair_object_new(_ptr: usize, b: u32) -> FuncPairObject {
    FuncPairObject { size_value: b, func_a: FUNC_A_ID, func_b: FUNC_B_ID }
}

/// 大容量バッファオブジェクト（0x400 バイト）。
#[derive(Debug)]
pub struct BigBufferObject {
    pub vtable_id: u32,
    pub size: usize,
    pub data: Vec<u8>,
    pub count: usize,
    pub capacity: usize,
    pub flag_20: bool,
    pub flag_21: bool,
    pub func_a: u32,
    pub func_b: u32,
}

/// 大容量バッファの仮想関数表識別子。
pub const BIG_BUFFER_VTABLE_ID: u32 = 0x010a_256c;

/// 大容量バッファの構築: 基底リセットシーム後に識別子を設定し、
/// サイズ 0x400 で確保し、個数・容量・フラグを 0 に、
/// 2 つの関数識別子を設定して自分を返す。
pub fn big_buffer_new(base_reset: &mut dyn FnMut()) -> BigBufferObject {
    base_reset();
    BigBufferObject {
        vtable_id: BIG_BUFFER_VTABLE_ID,
        size: 0x400,
        data: vec![0; 0x400],
        count: 0,
        capacity: 0,
        flag_20: false,
        flag_21: false,
        func_a: FUNC_A_ID,
        func_b: FUNC_B_ID,
    }
}

/// ファイル名構成要素。
#[derive(Default, Debug)]
pub struct FileNameComponents {
    pub drive: u8,
    pub folder_path: String,
    pub directory_component: String,
    pub base_name: String,
    pub extension: String,
}

impl FileNameComponents {
    /// 完全パスを構築する: 出力が無ければ false。
    /// 必要長（終端 1 + ドライブ 3 + 各部と区切り補正）を計算し、
    /// バッファ容量を超えれば false。各部を順に連結し、区切りが
    /// 無ければバックスラッシュを補い、拡張子には必要なら '.' を補う。
    pub fn build_full_path(&self, out: Option<&mut String>, buffer_size: usize) -> bool {
        let out = match out {
            None => return false,
            Some(o) => o,
        };
        let mut len = 1usize;
        if self.drive != 0 { len = 3; }
        for part in [&self.folder_path, &self.directory_component] {
            if !part.is_empty() {
                len += part.len();
                let c = part.as_bytes()[part.len() - 1];
                if c != b'\\' && c != b'/' { len += 1; }
            }
        }
        if !self.base_name.is_empty() {
            len += self.base_name.len();
        }
        if !self.extension.is_empty() {
            if !self.extension.starts_with('.') { len += 1; }
            len += self.extension.len();
        }
        if len > buffer_size { return false; }
        out.clear();
        if self.drive != 0 {
            out.push(self.drive as char);
            out.push(':');
        }
        for part in [&self.folder_path, &self.directory_component] {
            if !part.is_empty() {
                out.push_str(part);
                let c = out.as_bytes()[out.len() - 1];
                if c != b'\\' && c != b'/' {
                    out.push('\\');
                }
            }
        }
        if !self.base_name.is_empty() {
            out.push_str(&self.base_name);
        }
        if !self.extension.is_empty() {
            if !self.extension.starts_with('.') {
                out.push('.');
            }
            out.push_str(&self.extension);
        }
        true
    }
}

/// バッファ書き込みの状態エントリ。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BufferEntry {
    pub current: u8,
    pub written: u32,
    pub base: usize,
}

/// バッファ書き込み器。
#[derive(Default, Debug)]
pub struct BufferWriter {
    pub divisor: usize,
    pub threshold: u32,
    pub entries: Vec<BufferEntry>,
    pub current_index: usize,
    pub next_index: Option<usize>,
    pub freed: Vec<usize>,
}

impl BufferWriter {
    /// 1 バイト書き込む: 現在エントリの現在値を書き込み、
    /// バッファ位置と除数から商を計算して次値とし、書き込み数を増やす。
    /// 書き込み数が閾値に達し、次のエントリがあれば、最終エントリと
    /// 次エントリを必要に応じて入れ替えて最終エントリを解放し、
    /// 個数を減らして現在を保存し、次を現在へ繰り上げる。
    pub fn write_buffer_byte(&mut self, buffer: &mut [u8], buffer_offset: usize) {
        let state_idx = self.current_index;
        let value = self.entries[state_idx].current;
        buffer[0] = value;
        let quotient = (buffer_offset / self.divisor.max(1)) as u32;
        self.entries[state_idx].written += 1;
        self.entries[state_idx].current = quotient as u8;
        if self.entries[state_idx].written == self.threshold {
            if let Some(next) = self.next_index {
                let entry_idx = self.entries.len() - 1;
                if entry_idx == state_idx {
                    self.current_index = next;
                } else if entry_idx != next {
                    self.entries.swap(next, entry_idx);
                }
                self.freed.push(self.entries[entry_idx].base);
                self.entries.pop();
                let cur = self.current_index;
                self.next_index = Some(cur);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_flow() {
        fn noop() {}
        let mut reg = GlobalRegistry::default();
        assert!(!register_callback(&mut reg, noop, 42));
        assert_eq!(reg.callback_count, 1);
        let mut tls = 0u32;
        let mut order = Vec::new();
        init_system(&mut reg, None, Some(7), &mut tls, &mut order);
        assert!(reg.active);
        assert_eq!(reg.singleton, Some(7));
        assert!(reg.owned_singleton);
        assert_eq!(tls, 0);
        shutdown_system(&mut reg, &mut order);
        assert!(!reg.active);
        assert!(order.contains(&"singleton_free"));
    }
    #[test]
    fn build_path() {
        let c = FileNameComponents { drive: b'C', folder_path: "Data\\".into(), directory_component: String::new(), base_name: "test".into(), extension: "esp".into() };
        let mut out = String::new();
        assert!(c.build_full_path(Some(&mut out), 64));
        assert_eq!(out, "C:Data\\test.esp");
        assert!(!c.build_full_path(Some(&mut out), 4));
        assert!(!c.build_full_path(None, 64));
    }
    #[test]
    fn objects() {
        assert_eq!(pointer_pair_new(9).point_b, 0);
        assert_eq!(identified_object_new().vtable_id, IDENTIFIED_VTABLE_ID);
        let b = big_buffer_new(&mut || {});
        assert_eq!(b.data.len(), 0x400);
        assert_eq!(func_pair_object_new(0, 12).size_value, 12);
    }
    #[test]
    fn write_byte() {
        let mut w = BufferWriter { divisor: 2, threshold: 99, entries: vec![BufferEntry { current: 0xAB, written: 0, base: 0 }], current_index: 0, next_index: None, freed: Vec::new() };
        let mut buf = [0u8; 1];
        w.write_buffer_byte(&mut buf, 10);
        assert_eq!(buf, [0xAB]);
        assert_eq!(w.entries[0].current, 5);
        assert_eq!(w.entries[0].written, 1);
    }
}
