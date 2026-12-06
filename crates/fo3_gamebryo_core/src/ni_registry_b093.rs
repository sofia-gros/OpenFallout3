//! 登録表・プール・全域文字列まわりの小物のモデル。
//!
//! 自明な取得 2 件 (保持印の行): フィールドをそのまま返す。
//! 先行レーンでは自明な取得は下書きに含める例があり、本レーンも
//! 同じ判断で含める (理由は STATUS に記録)。
//! - 00830ca0 の行: 整数フィールド +0x2c を返す (引数は使わない)。
//! - 0083cb50 の行: +0x26 の 16 ビット値を符号なしで返す。
//!
//! 境界初期化 (00833b70 の行): 原点ビット 2 成分は全域値シームから
//! 取り、残りは原点 z = 0、範囲 x/y = 1、尺度 x/y = 0.5、
//! 有効 = 1、モード = 2 のリテラルで初期化する。
//!
//! 非空走査 (00833c80 の行): 引数が非 0 なら真。そうでなければ
//! 配列の 2 番目以降 (添字 1 から件数未満) に非 0 があれば真。
//! 結果に応じてフラグワードのビット 0 を立てる / 落とす。
//!
//! 全域文字列の解放: 先頭オブジェクトがあれば参照を減らし、
//! 続く 10 個の文字列スロットを解放シームへ順に渡す。
//!
//! アイテムデータ取得: 出力へまず 0 を書き、添字が件数以上か
//! 要素が空なら 0 を返す。そうでなければ出力へ要素の +0x04 を
//! 書き、要素の +0x08 を返す。
//!
//! ストリームエントリ更新: 形式が所有者の形式と違う、添字が
//! 範囲外かエントリ列が空、件数が最大件数より大きい、の
//! いずれかで偽。そうでなければエントリへ 6 フィールドを
//! 書き込む (サイズ = 形式 * ストライド)。
//!
//! プールへの返却 (00471210 の行): ノードのバイト 8 を 0 にし、
//! ロックシームを取り、次ポインタと第 2 ワードを 0 にして
//! 先頭ポインタをノードへつなぎ、カウンタを減らす。
//! カウンタが 0 になったらロック保持値を読み、比較交換シームで
//! 解放する。ロックまわりはシームとして分離する。
//!
//! 全域テスト呼び出し: 2 つの全域オブジェクトがあれば
//! それぞれ Test(1) を呼ぶ (シーム)。
//!
//! 文字列フィールド設定: 複写フラグが立っていれば文字列を
//! 複写シームで複製して持ち、そうでなければ参照のまま持つ。
//! 値ワードは常に対象へ書く。
//!
//! 状態 4 のディスパッチ: 保持者があり、その状態が 4 なら
//! 仮想呼び出しシームでディスパッチする。
//!
//! 方向光の複写: 基底複写シームの後、+0xf0 / +0xf4 / +0xf8 の
//! 3 浮動小数を複写する。

/// +0x2c の整数フィールドを持つ所有者。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Field2cOwner {
    /// +0x2c の値。
    pub field_2c: i32,
}

impl Field2cOwner {
    /// フィールドをそのまま返す (引数は原典でも使われない)。
    pub fn get_field_2c(&self, _arg: i32) -> i32 {
        self.field_2c
    }
}

/// +0x26 の 16 ビット件数を持つ所有者。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Count26Owner {
    /// +0x26 の値。
    pub count26: u16,
}

impl Count26Owner {
    /// 件数を符号なし整数で返す。
    pub fn get_count26(&self) -> u32 {
        self.count26 as u32
    }
}

/// 境界の初期化状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoundsState {
    /// 原点 x のビット値 (全域シーム由来)。
    pub origin_x_bits: u32,
    /// 原点 y のビット値 (全域シーム由来)。
    pub origin_y_bits: u32,
    /// 原点 z。
    pub origin_z: f32,
    /// 範囲 x。
    pub extent_x: f32,
    /// 範囲 y。
    pub extent_y: f32,
    /// 尺度 x。
    pub scale_x: f32,
    /// 尺度 y。
    pub scale_y: f32,
    /// 有効フラグ。
    pub enabled: u8,
    /// モード。
    pub mode: u8,
}

impl BoundsState {
    /// 全域由来の 2 成分を引数で受け、残りをリテラルで初期化する。
    pub fn new(origin_x_bits: u32, origin_y_bits: u32) -> Self {
        BoundsState {
            origin_x_bits,
            origin_y_bits,
            origin_z: 0.0,
            extent_x: 1.0,
            extent_y: 1.0,
            scale_x: 0.5,
            scale_y: 0.5,
            enabled: 1,
            mode: 2,
        }
    }
}

/// 非空走査の所有者 (配列とフラグワード)。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NonZeroScan {
    /// +0x20 の配列。
    pub items: Vec<i32>,
    /// +0x18 のフラグワード。
    pub flags: u16,
}

impl NonZeroScan {
    /// 引数か配列の 2 番目以降に非 0 があるかでビット 0 を更新する。
    pub fn update_flag(&mut self, arg: i32) {
        let mut found = arg != 0;
        if !found {
            let count = self.items.len();
            let mut index = 1usize;
            if index < count {
                let mut value = &self.items[1..];
                loop {
                    if value[0] != 0 {
                        found = true;
                        break;
                    }
                    value = &value[1..];
                    index += 1;
                    if index >= count {
                        break;
                    }
                }
            }
        }
        if found {
            self.flags |= 1;
        } else {
            self.flags &= 0xfffe;
        }
    }
}

/// 全域文字列の解放。先頭は参照カウント付きオブジェクト、
/// 続く 10 スロットは文字列解放シームへ渡す。
pub fn release_global_strings(
    first: &mut Option<&mut dyn FnMut()>,
    string_slots: &[u32; 10],
    release_string: &mut dyn FnMut(u32),
) {
    if let Some(dec_ref) = first {
        dec_ref();
    }
    for slot in string_slots {
        release_string(*slot);
    }
}

/// アイテム要素。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ItemElement {
    /// +0x04 の値。
    pub field04: i32,
    /// +0x08 の値。
    pub field08: i32,
}

/// アイテムデータ取得。
pub fn get_item_data(items: &[Option<ItemElement>], count: usize, index: usize, out: &mut i32) -> i32 {
    *out = 0;
    if index >= count {
        return 0;
    }
    let item = match items.get(index) {
        Some(Some(item)) => *item,
        _ => return 0,
    };
    *out = item.field04;
    item.field08
}

/// ストリームエントリ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StreamEntry {
    /// リソースポインタ (不透明ワード)。
    pub resource: usize,
    /// 件数。
    pub count: u32,
    /// 件数前値。
    pub value_before_count: u32,
    /// 経過時間。
    pub elapsed_time: u32,
    /// ストライド。
    pub stride: u32,
    /// サイズ。
    pub size: u32,
}

/// ストリームエントリ列の所有者。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StreamEntryOwner {
    /// 所有者の形式。
    pub format: u16,
    /// ストリーム添字上限。
    pub stream_index: u32,
    /// 最大件数。
    pub max_count: u16,
    /// エントリ列。
    pub entries: Vec<StreamEntry>,
}

impl StreamEntryOwner {
    /// エントリを更新する。拒否条件は原典の順序通り。
    #[allow(clippy::too_many_arguments)]
    pub fn update_entry(
        &mut self,
        index: u32,
        item_count: u32,
        start: u32,
        data: usize,
        format: u16,
        stride: u32,
        elapsed_ms: u32,
    ) -> bool {
        if format != self.format {
            return false;
        }
        if index >= self.stream_index || self.entries.is_empty() {
            return false;
        }
        if item_count > self.max_count as u32 {
            return false;
        }
        let entry = &mut self.entries[index as usize];
        entry.resource = data;
        entry.count = item_count;
        entry.value_before_count = elapsed_ms;
        entry.elapsed_time = start;
        entry.stride = stride;
        entry.size = format as u32 * stride;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trivial_getters() {
        assert_eq!(Field2cOwner { field_2c: -7 }.get_field_2c(123), -7);
        assert_eq!(Count26Owner { count26: 0xffff }.get_count26(), 65535);
    }

    #[test]
    fn bounds_literals() {
        let b = BoundsState::new(0x3f800000, 0x40000000);
        assert_eq!(b.origin_z, 0.0);
        assert_eq!(b.extent_x, 1.0);
        assert_eq!(b.scale_y, 0.5);
        assert_eq!(b.enabled, 1);
        assert_eq!(b.mode, 2);
        assert_eq!(b.origin_x_bits, 0x3f800000);
    }

    #[test]
    fn scan_flag() {
        let mut scan = NonZeroScan { items: vec![9, 0, 0], flags: 0x10 };
        scan.update_flag(0);
        assert_eq!(scan.flags, 0x10);
        let mut scan = NonZeroScan { items: vec![9, 0, 5], flags: 0 };
        scan.update_flag(0);
        assert_eq!(scan.flags, 1);
        // 先頭要素 (添字 0) は走査対象外
        let mut scan = NonZeroScan { items: vec![9], flags: 0 };
        scan.update_flag(0);
        assert_eq!(scan.flags, 0);
        // 引数非 0 は即真
        let mut scan = NonZeroScan { items: vec![], flags: 0 };
        scan.update_flag(3);
        assert_eq!(scan.flags, 1);
    }

    #[test]
    fn release_strings_order() {
        let mut log = Vec::new();
        let mut dec_calls = 0u32;
        let mut dec = || dec_calls += 1;
        let mut first: Option<&mut dyn FnMut()> = Some(&mut dec);
        release_global_strings(&mut first, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10], &mut |v| log.push(v));
        assert_eq!(dec_calls, 1);
        assert_eq!(log, vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
    }

    #[test]
    fn item_data() {
        let items = [Some(ItemElement { field04: 44, field08: 88 }), None];
        let mut out = -1;
        assert_eq!(get_item_data(&items, 2, 0, &mut out), 88);
        assert_eq!(out, 44);
        let mut out = -1;
        assert_eq!(get_item_data(&items, 2, 1, &mut out), 0);
        assert_eq!(out, 0);
        let mut out = -1;
        assert_eq!(get_item_data(&items, 2, 5, &mut out), 0);
        assert_eq!(out, 0);
    }

    #[test]
    fn entry_update_guards() {
        let mut owner = StreamEntryOwner {
            format: 4,
            stream_index: 2,
            max_count: 10,
            entries: vec![StreamEntry::default(); 2],
        };
        assert!(!owner.update_entry(0, 1, 0, 0, 5, 1, 0));
        assert!(!owner.update_entry(2, 1, 0, 0, 4, 1, 0));
        assert!(!owner.update_entry(0, 11, 0, 0, 4, 1, 0));
        assert!(owner.update_entry(1, 3, 7, 0x1234, 4, 5, 9));
        let e = owner.entries[1];
        assert_eq!(e.resource, 0x1234);
        assert_eq!(e.count, 3);
        assert_eq!(e.value_before_count, 9);
        assert_eq!(e.elapsed_time, 7);
        assert_eq!(e.stride, 5);
        assert_eq!(e.size, 20);
    }

    
    
    
    
    }
