//! 水系の小関数。正典根拠: vv-117/canon/00499af0.txt, 00495960.txt,
//! 0049f660.txt, 0049f550.txt。

/// 水エントリ生成と登録の外部処理 (生成は対象行 00493d50、登録は
/// 対象行 00496e90 の担当範囲)。
pub trait WaterEntryOps {
    /// エントリを生成し、結果識別子を返す (0 は失敗)。
    fn create_entry(&mut self, param1: i32, param2: u32, param3: f32) -> i32;
    /// 生成結果を登録する。
    fn register_entry(&mut self, param2: u32, result: i32);
}

/// 対象オブジェクト (オフセット 0x3c のフィールドを持つ)。
pub struct WaterObj {
    /// フィールド 0x3c。
    pub field3c: i32,
}

/// 正典 00499af0: ラッパ。param1 が非 0、または param2 が非 null で
/// その field3c が非 0 のときだけ生成を行い、結果が非 0 なら登録する。
pub fn water_entry_create_and_register(
    obj_param2: Option<&WaterObj>,
    param1: i32,
    param2: u32,
    param3: f32,
    ops: &mut dyn WaterEntryOps,
) {
    let cond = param1 != 0 || obj_param2.map(|o| o.field3c != 0).unwrap_or(false);
    if cond {
        let result = ops.create_entry(param1, param2, param3);
        if result != 0 {
            ops.register_entry(param2, result);
        }
    }
}

/// 参照識別子のグローバル群 (水更新で使う)。
pub struct WaterRefGlobals {
    /// 全体状態フラグ (state34)。
    pub state34: bool,
    /// 状態が真のときに使う参照。
    /// アクティブなときに使う参照。
    pub ref_when_active: u32,
    /// 非アクティブなときに使う参照。
    pub ref_when_inactive: u32,
    /// 完全一致を判定する型識別子。
    pub exact_type: u32,
}

/// 解決済みオブジェクト (型識別子と参照を持つ)。
pub struct ResolvedObject {
    /// 型識別子。
    pub type_id: u32,
    /// 参照。
    pub reference: u32,
}

/// 水オブジェクト (添字 3 の検索ができる)。
pub struct WaterObject {
    /// 検索結果 (添字 3)。
    pub lookup3: Option<ResolvedObject>,
}

/// 水エントリ。
pub struct WaterEntry {
    /// 型 (type フィールドを持つ型情報への参照)。
    pub type_code: Option<u8>,
    /// フラグビット列 (無い場合もある)。
    pub flag_bits: Option<u32>,
    /// 幾何取得の結果 (対象行 004941a0 の担当範囲)。
    pub geometry: Option<WaterObject>,
}

/// 水更新の引数。
pub struct WaterUpdateArg {
    /// エントリ列 (リンク順)。
    pub entries: Vec<WaterEntry>,
    /// 追加オブジェクト (無い場合もある)。
    pub extra: Option<WaterObject>,
    /// 引数自身の参照。
    pub reference: u32,
    /// アクティブか。
    pub active: bool,
}

/// 割り当てる参照の選択 (全体状態が真なら引数の参照、そうでなければ
/// アクティブ状態で 2 つのグローバル参照から選ぶ)。state34 のときに
/// 使う参照は引数の参照そのもの (正典の代入式どおり)。
fn pick_reference(arg_reference: u32, active: bool, globals: &WaterRefGlobals) -> u32 {
    if globals.state34 {
        arg_reference
    } else if active {
        globals.ref_when_active
    } else {
        globals.ref_when_inactive
    }
}

/// 正典 00495960: 水エントリ更新。リストの各エントリについて、
/// (型があり型コードが 6) または (フラグがあり (bits >> 27) & 1 が
/// 立ち全体状態が偽) のとき、幾何オブジェクトを取得し、添字 3 の
/// 解決結果が完全一致型なら参照を割り当てる (全体状態が真なら引数の
/// 参照、そうでなければアクティブ状態で 2 つのグローバル参照から
/// 選ぶ)。最後に extra があれば、その解決結果へ (完全一致の検査なし
/// に) 同じ割り当てを行う。
/// 注: extra 側は正典でも解決結果の null 検査が無く、null の場合は
/// 正典が落ちる。本実装でも None の場合は panic する (メモに記録)。
pub fn water_entry_update(arg: &mut WaterUpdateArg, globals: &WaterRefGlobals) {
    for i in 0..arg.entries.len() {
        let entry = &mut arg.entries[i];
        let by_type = entry.type_code.map(|t| t == 6).unwrap_or(false);
        let by_flags = entry
            .flag_bits
            .map(|bits| ((bits >> 27) as u8 & 1) == 1 && !globals.state34)
            .unwrap_or(false);
        if by_type || by_flags {
            if let Some(object) = entry.geometry.as_mut() {
                if let Some(result) = object.lookup3.as_mut() {
                    if result.type_id == globals.exact_type {
                        result.reference = pick_reference(arg.reference, arg.active, globals);
                    }
                }
            }
        }
    }
    if let Some(extra) = arg.extra.as_mut() {
        let result = extra
            .lookup3
            .as_mut()
            .expect("extra lookup result must exist (canon dereferences it unchecked)");
        result.reference = pick_reference(arg.reference, arg.active, globals);
    }
}

/// 名前保持オブジェクト (名前文字列を持つ)。
pub struct NameHolder {
    /// 名前 (空の場合は空文字列として読む)。
    pub name: Option<String>,
}

impl NameHolder {
    /// 名前を取得する (無ければ空文字列)。
    pub fn get_name(&self) -> &str {
        self.name.as_deref().unwrap_or("")
    }
}

/// 名前保持への参照を持つオブジェクト (コピー構築の対象)。
pub struct NamedObject {
    /// 基底部の値。
    pub base_value: i32,
    /// 名前保持オブジェクト。
    pub name_holder: NameHolder,
}

/// 正典 0049f660: コピーコンストラクタ。基底をコピーし、新しい名前
/// 保持オブジェクトを作って、コピー元の名前を (上限引数 0 で) 設定
/// する。
pub fn named_object_copy(other: &NamedObject) -> NamedObject {
    let holder = NameHolder { name: Some(other.name_holder.get_name().to_string()) };
    NamedObject { base_value: other.base_value, name_holder: holder }
}

/// 参照カウントオブジェクト (解放判定を持つ)。
pub struct RefCountedObject {
    /// 参照カウント。
    pub count: i32,
    /// 解放デストラクタが呼ばれたか。
    pub destroyed: bool,
}

impl RefCountedObject {
    /// 参照を 1 つ手放す。カウントが 0 になったら解放処理を呼ぶ。
    pub fn release(&mut self) {
        self.count -= 1;
        if self.count == 0 {
            self.destroyed = true;
        }
    }
}

/// 2 つのグローバル参照オブジェクト。
pub struct ReleaseGlobals {
    /// 第 1 グローバル。
    pub first: Option<RefCountedObject>,
    /// 第 2 グローバル。
    pub second: Option<RefCountedObject>,
    /// 解放デストラクタが呼ばれた記録 (観測用)。
    pub destroyed_log: Vec<bool>,
}

/// 正典 0049f550: 2 つのグローバルについて、非 null なら Release して
/// null に戻す (null 代入はガードの中にある正典の形)。
pub fn release_global_pair(globals: &mut ReleaseGlobals) {
    if let Some(obj) = globals.first.as_mut() {
        obj.release();
        if obj.destroyed {
            globals.destroyed_log.push(true);
        }
    }
    globals.first = None;
    if let Some(obj) = globals.second.as_mut() {
        obj.release();
        if obj.destroyed {
            globals.destroyed_log.push(true);
        }
    }
    globals.second = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Ops {
        created: Vec<(i32, u32, f32)>,
        registered: Vec<(u32, i32)>,
        next_result: i32,
    }
    impl WaterEntryOps for Ops {
        fn create_entry(&mut self, p1: i32, p2: u32, p3: f32) -> i32 {
            self.created.push((p1, p2, p3));
            self.next_result
        }
        fn register_entry(&mut self, p2: u32, result: i32) {
            self.registered.push((p2, result));
        }
    }

    #[test]
    fn wrapper_gates() {
        let mut ops = Ops { created: vec![], registered: vec![], next_result: 5 };
        // 両方ゼロなら何もしない
        water_entry_create_and_register(Some(&WaterObj { field3c: 0 }), 0, 1, 1.0, &mut ops);
        assert!(ops.created.is_empty());
        // param2 の field3c があれば生成+登録
        water_entry_create_and_register(Some(&WaterObj { field3c: 2 }), 0, 1, 1.0, &mut ops);
        assert_eq!(ops.created.len(), 1);
        assert_eq!(ops.registered, vec![(1, 5)]);
        // 結果 0 なら登録しない
        ops.next_result = 0;
        water_entry_create_and_register(None, 3, 1, 1.0, &mut ops);
        assert_eq!(ops.registered.len(), 1);
    }

    fn globals() -> WaterRefGlobals {
        WaterRefGlobals {
            state34: false,
            ref_when_active: 200,
            ref_when_inactive: 300,
            exact_type: 77,
        }
    }

    #[test]
    fn entry_update_assigns_by_active() {
        let mut arg = WaterUpdateArg {
            entries: vec![WaterEntry {
                type_code: Some(6),
                flag_bits: None,
                geometry: Some(WaterObject {
                    lookup3: Some(ResolvedObject { type_id: 77, reference: 0 }),
                }),
            }],
            extra: None,
            reference: 999,
            active: true,
        };
        water_entry_update(&mut arg, &globals());
        assert_eq!(
            arg.entries[0].geometry.as_ref().unwrap().lookup3.as_ref().unwrap().reference,
            200
        );
    }

    #[test]
    fn named_copy_and_release() {
        let src = NamedObject {
            base_value: 4,
            name_holder: NameHolder { name: Some("abc".to_string()) },
        };
        let copied = named_object_copy(&src);
        assert_eq!(copied.base_value, 4);
        assert_eq!(copied.name_holder.get_name(), "abc");
        let mut g = ReleaseGlobals {
            first: Some(RefCountedObject { count: 1, destroyed: false }),
            second: None,
            destroyed_log: vec![],
        };
        release_global_pair(&mut g);
        assert!(g.first.is_none());
        assert_eq!(g.destroyed_log, vec![true]);
    }
}
