//! 位置キー・データ群（スロット状態更新、保持オブジェクトの破棄と生成、
//! キー等値比較、色キー設定、補間評価、保存、カメラパス追加）の下書き。
//!
//! テーブル参照や外部呼び出しは名前つきシームで表し、代入順序と
//! 参照カウントの増減順序はトレースどおりに再現する。

/// 位置キーデータの中核フィールド。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PosKeyDataCore {
    /// キー配列ハンドル（0 = 無し）。
    pub key_array: u64,
    /// キー数。
    pub num_keys: u32,
    /// 要求種別。
    pub request_type: u32,
    /// キー1件のバイト数。
    pub key_data_size: u32,
}

impl PosKeyDataCore {
    /// スロット状態の更新。キー配列を局所へ写し、更新シームに
    /// (1, 要求種別, キー配列, キー数, 引数1, 引数2) を渡し、結果を戻す。
    pub fn update_slot_states(
        &mut self,
        update: impl FnOnce(u32, u32, &mut u64, &mut u32, f32, f32),
        arg1: f32,
        arg2: f32,
    ) {
        let mut keys = self.key_array;
        update(1, self.request_type, &mut keys, &mut self.num_keys, arg1, arg2);
        self.key_array = keys;
    }

    /// 色キーの設定。既存キー配列があれば旧要求種別の解放シームを呼び、
    /// 新しいキーがあればサイズ取得シームで大きさを求めて差し替え、
    /// 無ければ全フィールドを初期状態へ戻す。
    pub fn set_color_keys(
        &mut self,
        keys: u64,
        count: u32,
        key_type: u32,
        free: impl FnOnce(u32, u64),
        size_for_type: impl FnOnce(u32) -> u32,
    ) {
        if self.key_array != 0 {
            free(self.request_type, self.key_array);
        }
        if keys != 0 && count != 0 {
            self.key_data_size = size_for_type(key_type);
            self.key_array = keys;
            self.num_keys = count;
            self.request_type = key_type;
        } else {
            self.num_keys = 0;
            self.key_array = 0;
            self.request_type = 0;
            self.key_data_size = 0;
        }
    }
}

/// キー等値比較。同種チェック→件数・種別・サイズ比較→キーごとの
/// 等値関数で全件比べる。等値関数は種別テーブルから呼び出し側が引いて渡す。
pub fn pos_keys_equal(
    is_same: bool,
    num_keys: u32,
    other_num_keys: u32,
    request_type: u32,
    other_request_type: u32,
    key_data_size: u32,
    other_key_data_size: u32,
    keys: &[u8],
    other_keys: &[u8],
    equal_fn: &dyn Fn(&[u8], &[u8]) -> bool,
) -> bool {
    if !is_same {
        return false;
    }
    if num_keys != other_num_keys
        || request_type != other_request_type
        || key_data_size != other_key_data_size
    {
        return false;
    }
    let equal = equal_fn;
    let size = key_data_size as usize;
    for i in 0..num_keys as usize {
        let offset = i * size;
        if !equal(&keys[offset..offset + size], &other_keys[offset..offset + size]) {
            return false;
        }
    }
    true
}

/// キー保持オブジェクト。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeyHolder {
    /// キー数。
    pub count: u32,
    /// キー配列ハンドル。
    pub keys: u64,
    /// 種別。
    pub key_type: u32,
    /// 種別テーブルから引いたタグ。
    pub tag: u32,
}

impl KeyHolder {
    /// キー設定。キーと件数が両方ある場合だけタグ・キー・件数・種別の順で
    /// 格納し、そうでなければ件数・キー・タグ・種別の順で 0 に戻す。
    pub fn set_keys(&mut self, keys: u64, num_keys: u32, key_type: u32, tag_for_type: impl Fn(u32) -> u32) {
        if keys != 0 && num_keys != 0 {
            self.tag = tag_for_type(key_type);
            self.keys = keys;
            self.count = num_keys;
            self.key_type = key_type;
        } else {
            self.count = 0;
            self.keys = 0;
            self.tag = 0;
            self.key_type = 0;
        }
    }

    /// 破棄。保持フィールドを退避し、表タグを設定してから、退避した値が
    /// あれば解放テーブル経由で解放し、最後に基底の破棄シームを呼ぶ。
    pub fn destroy(
        &mut self,
        free_at: impl Fn(u64),
        base_destroy: impl FnOnce(),
    ) {
        let p = self.keys;
        if p != 0 {
            free_at(p);
        }
        base_destroy();
    }
}

/// 生成されるアニメーション保持オブジェクト。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AnimHolderObject {
    /// フィールド 0x08（0 初期化）。
    pub m08: u32,
    /// フィールド 0x0c（0 初期化）。
    pub m0c: u32,
    /// フィールド 0x10（0 初期化）。
    pub m10: u32,
    /// フィールド 0x14（0 初期化）。
    pub m14: u32,
    /// 仮想関数表タグが設定済みか。
    pub vtable_set: bool,
}

/// 割り当て→基底初期化→4フィールドの 0 化→表タグ設定の生成。
/// 割り当てに失敗したら無しを返す。
pub fn create_anim_holder(
    alloc: impl FnOnce() -> Option<AnimHolderObject>,
    base_init: impl FnOnce(&mut AnimHolderObject),
) -> Option<AnimHolderObject> {
    let mut p = alloc()?;
    base_init(&mut p);
    p.m08 = 0;
    p.m0c = 0;
    p.m10 = 0;
    p.m14 = 0;
    p.vtable_set = true;
    Some(p)
}

/// 補間評価のシーム。
pub trait InterpWorld {
    /// 一時オブジェクトの生成（0 = 失敗）。
    fn create_temp(&mut self) -> u64;
    /// 参照カウントを増やす。
    fn inc_ref(&mut self, obj: u64);
    /// 参照カウントを減らす。
    fn dec_ref(&mut self, obj: u64);
    /// 補間評価。本体フィールドと時刻引数から2つの出力値を得る。
    fn evaluate(
        &mut self,
        flag: u32,
        m10: u32,
        m0c: i32,
        m08: i32,
        a1: f32,
        a2: f32,
        out1: &mut u32,
        out2: &mut u32,
    );
    /// 評価結果の適用。
    fn apply(&mut self, obj: u64, out1: u32, out2: u32, m10: u32);
}

/// 補間評価つきの対象差し替え（部分着地：参照カウントの増減順序と
/// 差し替え条件はトレースどおり）。
pub struct InterpEvaluator {
    /// 有効件数フィールド（0 より大きい場合だけ評価する）。
    pub m08: i32,
    /// フィールド 0x0c。
    pub m0c: u32,
    /// フィールド 0x10。
    pub m10: u32,
}

impl InterpEvaluator {
    /// 評価して出力先の参照を差し替える。
    pub fn evaluate_into(&self, world: &mut impl InterpWorld, a1: f32, a2: f32, target: &mut u64) {
        let tmp = world.create_temp();
        let p = tmp;
        if p != 0 {
            world.inc_ref(p);
            if self.m08 > 0 {
                let mut out1: u32 = 0;
                let mut out2: u32 = 0;
                world.evaluate(
                    1,
                    self.m10,
                    self.m0c as i32,
                    self.m08,
                    a1,
                    a2,
                    &mut out1,
                    &mut out2,
                );
                world.apply(p, out1, out2, self.m10);
                let old = *target;
                if old != p {
                    if old != 0 {
                        world.dec_ref(old);
                    }
                    *target = p;
                    world.inc_ref(p);
                }
            }
            world.dec_ref(p);
        }
        if tmp != 0 {
            world.dec_ref(tmp);
        }
    }
}

/// 型つき保存データ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TypedSaveData {
    /// 件数。
    pub count: u32,
    /// 種別。
    pub data_type: u32,
    /// リソースハンドル。
    pub resource: u64,
}

impl TypedSaveData {
    /// 保存。基底保存→件数の書き込み→件数が正なら種別の書き込みと
    /// 種別テーブルから引いた保存シームの呼び出し。
    pub fn save(
        &self,
        base_save: impl FnOnce(),
        write_u32: &mut impl FnMut(u32),
        save_typed: impl FnOnce(u32, u64, u32),
    ) {
        base_save();
        write_u32(self.count);
        if self.count > 0 {
            write_u32(self.data_type);
            save_typed(self.data_type, self.resource, self.count);
        }
    }
}

/// カメラパス追加のパラメータ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CameraPathParam {
    /// 件数（容量判定に使う）。
    pub count: u32,
    /// 挿入位置。
    pub index: u32,
    /// 拡張時の加算値。
    pub extra: u32,
}

/// カメラパス追加のシーム。
pub trait CameraPathWorld {
    /// パス項目の追加（前段処理）。
    fn append_entries(&mut self);
    /// 大域値の複製。
    fn clone_global(&mut self) -> u64;
    /// 名前つき値の生成（件数を渡す）。
    fn make_named(&mut self, count: u32) -> u64;
    /// 容量の拡張。
    fn grow(&mut self, amount: u32);
    /// 位置への挿入。
    fn insert(&mut self, index: u32, value: u64);
}

/// カメラパスへの2件追加。複製値→（必要なら拡張）→挿入、
/// 名前つき値→（必要なら拡張）→挿入、の順を2回繰り返す。
pub fn append_camera_path(param: &CameraPathParam, world: &mut impl CameraPathWorld) {
    world.append_entries();
    let mut value = world.clone_global();
    let mut index = param.index;
    if index >= param.count {
        world.grow(param.extra + index);
    }
    world.insert(index, value);
    value = world.make_named(param.count);
    index = param.index;
    if index >= param.count {
        world.grow(param.extra + index);
    }
    world.insert(index, value);
    let _ = value;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn set_color_keys_reset() {
        let mut core = PosKeyDataCore {
            key_array: 5,
            num_keys: 3,
            request_type: 2,
            key_data_size: 8,
        };
        let freed = RefCell::new(0u64);
        core.set_color_keys(
            0,
            0,
            1,
            |t, a| {
                assert_eq!(t, 2);
                *freed.borrow_mut() = a;
            },
            |_| panic!("no size"),
        );
        assert_eq!(*freed.borrow(), 5);
        assert_eq!(core, PosKeyDataCore::default());
    }

    #[test]
    fn keys_equal_compares_all() {
        let eq = |a: &[u8], b: &[u8]| a == b;
        assert!(pos_keys_equal(
            true, 2, 2, 1, 1, 2, 2, &[1, 2, 3, 4], &[1, 2, 3, 4], &eq
        ));
        assert!(!pos_keys_equal(
            true, 2, 2, 1, 1, 2, 2, &[1, 2, 3, 4], &[1, 2, 3, 9], &eq
        ));
        assert!(!pos_keys_equal(
            false, 2, 2, 1, 1, 2, 2, &[1, 2, 3, 4], &[1, 2, 3, 4], &eq
        ));
    }

    #[test]
    fn holder_set_and_destroy() {
        let mut h = KeyHolder::default();
        h.set_keys(7, 3, 2, |t| t + 100);
        assert_eq!(
            h,
            KeyHolder {
                count: 3,
                keys: 7,
                key_type: 2,
                tag: 102
            }
        );
        h.set_keys(0, 3, 2, |_| panic!("no tag"));
        assert_eq!(h, KeyHolder::default());
    }

    #[test]
    fn save_writes_only_when_nonempty() {
        let written = RefCell::new(Vec::new());
        let data = TypedSaveData {
            count: 2,
            data_type: 5,
            resource: 9,
        };
        data.save(
            || {},
            &mut |v| written.borrow_mut().push(v),
            |t, r, c| assert_eq!((t, r, c), (5, 9, 2)),
        );
        assert_eq!(*written.borrow(), vec![2, 5]);
        let empty = TypedSaveData::default();
        written.borrow_mut().clear();
        empty.save(|| {}, &mut |v| written.borrow_mut().push(v), |_, _, _| {
            panic!("no typed save")
        });
        assert_eq!(*written.borrow(), vec![0]);
    }
}
