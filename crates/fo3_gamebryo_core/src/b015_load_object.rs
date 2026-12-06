//! 読み込みオブジェクトの後処理と、ワールド差し替え、構築カウンタ。
//!
//! フラグのバイトスワップ条件・バージョン条件・種別マスク判定は
//! トレースの評価順序そのままで着地させる。配置生成行は生成先の
//! 実体が後段接続のためシームとして残す。
//!
//! 部分着地: ワールド差し替え行は参照カウント増減とロック区間の
//! 順序を中核にし、ロック対象の実処理はシームに残す。構築行は
//! カウンタ加算とフィールド 0 初期化の順序のみを着地させる。

/// 読み込みデータ。フラグと実データ領域を持つ。
#[derive(Clone, Debug, Default)]
pub struct LoadData {
    /// フラグ値。
    pub flags: u32,
    /// 実データ（解放判定の対象）。
    pub payload: Option<Vec<u8>>,
}

/// 読み込み後処理のシーム群。
pub trait LoadObjectSeams {
    /// ストリームの準備。
    fn prepare(&mut self);
    /// 基底読み込み。
    fn load_base(&mut self);
    /// 物理データのエンディアン交換。
    fn swap_endian(&mut self, data: &mut LoadData);
    /// データ領域の解放。
    fn clear_payload(&mut self, data: &mut LoadData);
}

/// 読み込み後処理を実行する。
///
/// 手順: 準備 → 基底読み込み → データ取得（引数で与える）。エンディアン
/// が 1 でなければ交換シームを呼ぶ。データがあれば解放シームを呼ぶ。
/// 再びエンディアンが 1 でなければフラグをバイトスワップする。
/// バージョン 9 未満かつフラグ 0x20 が立っていれば、そのビットを
/// 落として 0x8000 を立てる。種別 (flags & 0x7f) が 8 か 0x1d なら
/// フラグ 0x4000 を落とす。
pub fn post_process_load(
    endian: u32,
    version: u32,
    data: &mut Option<LoadData>,
    seams: &mut dyn LoadObjectSeams,
) {
    seams.prepare();
    seams.load_base();
    if endian != 1 {
        if let Some(d) = data.as_mut() {
            seams.swap_endian(d);
        }
    }
    if data.is_some() {
        let d = data.as_mut().unwrap();
        seams.clear_payload(d);
    }
    if endian != 1 {
        if let Some(d) = data.as_mut() {
            d.flags = d.flags.swap_bytes();
        }
    }
    if let Some(d) = data.as_mut() {
        if version < 9 && (d.flags & 0x20) != 0 {
            d.flags = (d.flags & !0x20) | 0x8000;
        }
        let kind = d.flags & 0x7f;
        if kind == 8 || kind == 0x1d {
            d.flags &= !0x4000;
        }
    }
}

/// 配置生成のシーム。サイズ 0x50 の領域へ対象を構築する。
pub trait PlacementFactory {
    /// 配置生成を行い、生成物の識別子を返す。
    fn construct_in_place(&mut self) -> usize;
}

/// 引数を一切使わず、配置生成シームを 1 回呼ぶ。
pub fn construct_ignoring_args(
    _arg0: usize,
    _arg1: usize,
    _arg2: usize,
    _arg3: usize,
    factory: &mut dyn PlacementFactory,
) -> usize {
    factory.construct_in_place()
}

/// 参照カウントつきワールドのシーム。
pub trait WorldHooks {
    /// ロックする。
    fn lock(&mut self, world: usize);
    /// ロックを外す。
    fn unlock(&mut self, world: usize);
    /// 旧ワールド側の登録解除処理。
    fn remove_entry(&mut self, world: usize);
    /// 新ワールド側への登録処理。
    fn add_entry(&mut self, world: usize, owner: usize);
    /// 参照カウントを減らす。結果を返す。
    fn decrement_ref(&mut self, world: usize) -> i32;
    /// 参照カウントを増やす。
    fn increment_ref(&mut self, world: usize);
    /// 参照カウントが尽きたオブジェクトを破棄する。
    fn delete_this(&mut self, world: usize);
}

/// ワールド保持体。現在のワールド識別子を持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorldHolder {
    /// 現在のワールド（0 = なし）。
    pub world: usize,
}

impl WorldHolder {
    /// ワールドを差し替える。同値なら何もしない。
    ///
    /// 手順: 旧ワールドがあれば ロック → 登録解除 → アンロック。
    /// 現在値が差し替え先と変わっていれば、旧値の参照を減らし
    /// （0 になれば破棄）、新しい値を設定して参照を増やし、
    /// ロック → 登録 → アンロックを行う。
    pub fn set_world(&mut self, new_world: usize, owner: usize, hooks: &mut dyn WorldHooks) {
        if self.world == new_world {
            return;
        }
        let old = self.world;
        if old != 0 {
            hooks.lock(old);
            hooks.remove_entry(old);
            hooks.unlock(old);
        }
        if self.world != new_world {
            if self.world != 0 {
                let current = self.world;
                if hooks.decrement_ref(current) == 0 {
                    hooks.delete_this(current);
                }
            }
            self.world = new_world;
            if self.world != 0 {
                hooks.increment_ref(self.world);
            }
            let current = self.world;
            if current != 0 {
                hooks.lock(current);
                hooks.add_entry(current, owner);
                hooks.unlock(current);
            }
        }
    }
}

/// 構築カウンタ群。4 つの独立カウンタ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ConstructCounters {
    /// カウンタ 1。
    pub counter1: u32,
    /// カウンタ 2。
    pub counter2: u32,
    /// カウンタ 3。
    pub counter3: u32,
    /// カウンタ 4。
    pub counter4: u32,
}

/// 構築対象のフィールド。テーブル識別子と 2 つの整数フィールド。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ConstructFields {
    /// 現在のテーブル識別子。
    pub vtable_id: u32,
    /// フィールド fc。
    pub field_fc: i32,
    /// フィールド f10。
    pub field_f10: i32,
    /// フィールド f14。
    pub field_f14: i32,
}

/// 構築処理。初期化シーム → テーブル差し替えとカウンタ加算を
/// 4 段繰り返す。各段で f14 は 0 に戻される（2 段目以降）。
pub fn construct_counted(
    fields: &mut ConstructFields,
    counters: &mut ConstructCounters,
    table_ids: [u32; 4],
    mut initialize: impl FnMut(),
) {
    initialize();
    fields.vtable_id = table_ids[0];
    fields.field_fc = 0;
    fields.field_f10 = 0;
    counters.counter1 += 1;
    fields.vtable_id = table_ids[1];
    counters.counter2 += 1;
    fields.vtable_id = table_ids[2];
    counters.counter3 += 1;
    fields.field_f14 = 0;
    fields.vtable_id = table_ids[3];
    counters.counter4 += 1;
    fields.field_f14 = 0;
}

/// 一時効果オブジェクトの構築シーム。
pub trait TempEffectCtor {
    /// 基底構築を呼ぶ。
    fn call_base_ctor(&mut self);
}

/// 一時効果オブジェクトを構築する。基底構築を呼び、テーブル識別子を
/// 設定し、オフセット 0x0c のフィールドへ 0 を書き、自分を返す。
pub fn construct_temp_effect(
    table_id: u32,
    field_0c: &mut i32,
    ctor: &mut dyn TempEffectCtor,
) -> (u32, i32) {
    ctor.call_base_ctor();
    *field_0c = 0;
    (table_id, *field_0c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Seams {
        order: Vec<&'static str>,
    }
    impl LoadObjectSeams for Seams {
        fn prepare(&mut self) {
            self.order.push("prepare");
        }
        fn load_base(&mut self) {
            self.order.push("load_base");
        }
        fn swap_endian(&mut self, _d: &mut LoadData) {
            self.order.push("swap");
        }
        fn clear_payload(&mut self, d: &mut LoadData) {
            self.order.push("clear");
            d.payload = None;
        }
    }

    #[test]
    fn post_process_flag_rules() {
        // endian != 1 で flags 0x20 を持つ値は、スワップ後に 0x20→0x8000 化される
        let mut seams = Seams::default();
        let mut data = Some(LoadData {
            flags: 0x2000_0000, // スワップで 0x20 になる
            payload: Some(vec![1]),
        });
        post_process_load(0, 8, &mut data, &mut seams);
        assert_eq!(seams.order, vec!["prepare", "load_base", "swap", "clear"]);
        assert_eq!(data.unwrap().flags, 0x8000);
    }

    #[test]
    fn post_process_kind_clears_0x4000() {
        let mut seams = Seams::default();
        let mut data = Some(LoadData {
            flags: 0x4008,
            payload: None,
        });
        post_process_load(1, 10, &mut data, &mut seams);
        assert_eq!(data.unwrap().flags, 0x0008);
    }

    #[derive(Default)]
    struct Hooks {
        log: Vec<String>,
        ref_count: i32,
    }
    impl WorldHooks for Hooks {
        fn lock(&mut self, w: usize) {
            self.log.push(format!("lock{w}"));
        }
        fn unlock(&mut self, w: usize) {
            self.log.push(format!("unlock{w}"));
        }
        fn remove_entry(&mut self, w: usize) {
            self.log.push(format!("remove{w}"));
        }
        fn add_entry(&mut self, w: usize, _o: usize) {
            self.log.push(format!("add{w}"));
        }
        fn decrement_ref(&mut self, _w: usize) -> i32 {
            self.ref_count -= 1;
            self.ref_count
        }
        fn increment_ref(&mut self, _w: usize) {
            self.ref_count += 1;
        }
        fn delete_this(&mut self, w: usize) {
            self.log.push(format!("delete{w}"));
        }
    }

    #[test]
    fn set_world_same_value_is_noop_and_swap_orders_hooks() {
        let mut holder = WorldHolder { world: 3 };
        let mut hooks = Hooks {
            log: Vec::new(),
            ref_count: 1,
        };
        holder.set_world(3, 1, &mut hooks);
        assert!(hooks.log.is_empty());
        holder.set_world(5, 1, &mut hooks);
        assert_eq!(
            hooks.log,
            vec!["lock3", "remove3", "unlock3", "delete3", "lock5", "add5", "unlock5"]
        );
        assert_eq!(holder.world, 5);
    }

    #[test]
    fn construct_counted_increments_each_counter_once() {
        let mut fields = ConstructFields::default();
        let mut counters = ConstructCounters::default();
        construct_counted(&mut fields, &mut counters, [10, 20, 30, 40], || {});
        assert_eq!(
            counters,
            ConstructCounters {
                counter1: 1,
                counter2: 1,
                counter3: 1,
                counter4: 1
            }
        );
        assert_eq!(fields.vtable_id, 40);
        assert_eq!(fields.field_f14, 0);
    }
}
