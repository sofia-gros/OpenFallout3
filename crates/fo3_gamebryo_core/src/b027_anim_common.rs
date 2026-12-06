//! アニメーション系データの共通モデル（無効値センチネル、3成分点、キー配列保持）。
//!
//! 無効値センチネルは原典の大域定数で、float 版は -FLT_MAX
//! （-3.4028234663852886e+38）であることがトレース内のリテラルから分かる。

/// float 無効値センチネル（補間器の「値なし」を表す）。
pub const INVALID_FLOAT: f32 = -3.4028234663852886e+38;
/// 時刻無効値センチネル（この時刻では更新を拒否する）。
pub const INVALID_TIME: f32 = -3.4028234663852886e+38;

/// 3成分点（x, y, z）。
pub type Point3 = [f32; 3];
/// ゼロ点。
pub const ZERO_POINT: Point3 = [0.0, 0.0, 0.0];
/// 既定点（全成分が無効値センチネル）。
pub const INVALID_POINT: Point3 = [INVALID_FLOAT, INVALID_FLOAT, INVALID_FLOAT];

/// ビューア文字列の収集先（文字列リストへの追記が計算トレースの対象）。
pub type ViewerStrings = Vec<String>;

/// キー配列の保持状態（キー数・キー配列の有無・要求型・キー要素サイズ）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct KeySet {
    /// キー数。
    pub num_keys: u32,
    /// キー配列を保持しているか。
    pub has_keys: bool,
    /// 要求型（キー型の識別値。0 は補間なし）。
    pub request_type: u32,
    /// キー要素のバイトサイズ。
    pub key_data_size: u8,
}

impl KeySet {
    /// キー配列差し替えの共通トレース。
    ///
    /// 旧配列があれば旧要求型で削除ディスパッチ（`on_delete` シーム）を呼び、
    /// 新キーがあり数が 0 でなければ型別ストライド表から要素サイズを引いて
    /// 保持し、そうでなければ空状態（要求型 0・要素サイズ 0）にする。
    pub fn replace_keys(
        &mut self,
        has_new_keys: bool,
        count: u32,
        key_type: u32,
        stride_table: &[u8],
        on_delete: &mut dyn FnMut(u32),
    ) {
        if self.has_keys {
            on_delete(self.request_type);
        }
        if has_new_keys && count != 0 {
            self.num_keys = count;
            self.has_keys = true;
            self.request_type = key_type;
            self.key_data_size = stride_table[key_type as usize];
        } else {
            self.num_keys = 0;
            self.has_keys = false;
            self.request_type = 0;
            self.key_data_size = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replace_keys_sets_stride_from_table() {
        let mut set = KeySet::default();
        let table = [8u8, 12, 16];
        let mut deleted = Vec::new();
        set.replace_keys(true, 5, 2, &table, &mut |t| deleted.push(t));
        assert_eq!(set.num_keys, 5);
        assert_eq!(set.key_data_size, 16);
        assert!(deleted.is_empty());
        // 旧配列がある状態で空に差し替えると旧型で削除され、空状態になる。
        set.replace_keys(false, 0, 1, &table, &mut |t| deleted.push(t));
        assert_eq!(deleted, vec![2]);
        assert_eq!(set, KeySet::default());
    }

    #[test]
    fn invalid_point_is_all_sentinel() {
        assert_eq!(INVALID_POINT, [INVALID_FLOAT; 3]);
        assert_eq!(ZERO_POINT, [0.0; 3]);
    }
}
