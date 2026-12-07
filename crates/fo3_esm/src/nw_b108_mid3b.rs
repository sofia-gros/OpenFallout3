// B108 下書き（分割後半）。
pub fn update_props_precheck(enabled: bool, supported: bool) -> bool {
    enabled && supported
}

/// VA 0049dd00 の残部シーム。
pub fn update_props_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049dd70（部分着地）: 状態ワードへ 3 を書く前段。
pub fn update_state_word(word: &mut i32) {
    *word = 3;
}

/// VA 0049dd70 の残部シーム。
pub fn update_dd70_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049de40（部分着地）: 制御節点走査本体。シーム。
pub fn ctrl_update_scan(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049dec0: 節点配列から対象を探して 0 にし、子へ再帰する走査部。
pub fn clear_and_recurse(
    slots: &mut [Option<i32>],
    target: i32,
    sentinel: usize,
    recurse: &mut dyn FnMut(),
) {
    for i in 0..slots.len() {
        if slots[i] == Some(target) {
            if i != sentinel {
                slots[i] = None;
            }
            break;
        }
    }
    recurse();
}

/// VA 0049df50: 識別子が番兵と違えば解放シームを呼び、子へ再帰する。
pub fn release_and_recurse(
    id: i32,
    sentinel: i32,
    release: &mut dyn FnMut(i32),
    recurse: &mut dyn FnMut(),
) {
    if id != sentinel {
        release(id);
    }
    recurse();
}

/// VA 0049dfc0（部分着地）: 制御列を辿り 2 種の部品へ値を配る走査。シーム。
pub fn ctrl_distribute(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049e150（部分着地）: 保存本体。シーム。
pub fn save_nodes_e150(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049e1c0（部分着地）: ビット 3 が立っていないときだけ解決へ進む前段。
pub fn resolve_precheck(bit3: bool) -> bool {
    !bit3
}

/// VA 0049e1c0 の残部シーム。
pub fn resolve_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049e250: リスト・所有者・所有者検査呼び出しの短絡条件が揃い、
/// 項目なしの節点で打ち切り、それ以外は述語（引数は常に true）が
/// 全て真なら true。
pub fn all_items_ok(
    has_list: bool,
    has_owner: bool,
    owner_check: &mut dyn FnMut() -> bool,
    items: &[Option<i32>],
    pred: &mut dyn FnMut(bool) -> bool,
) -> bool {
    if !has_list || !has_owner || !owner_check() {
        return false;
    }
    for item in items {
        match item {
            None => break,
            Some(_) => {
                if !pred(true) {
                    return false;
                }
            }
        }
    }
    true
}

/// VA 0049e2c0（部分着地）: 保存本体。シーム。
pub fn save_nodes_e2c0(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049e490（部分着地）: 種別 55 でなければ false の前段。
pub fn region_load_precheck(kind: i32) -> bool {
    kind == 55
}

/// VA 0049e490 の残部シーム。
pub fn region_load_rest(rest: &mut dyn FnMut() -> bool) -> bool {
    rest()
}

/// VA 0049e730: ヘルパがあれば停止させ、リストを頭から取り除きながら破棄する。
pub fn stop_and_drain(
    has_helper: bool,
    stop: &mut dyn FnMut(),
    items: &mut Vec<i32>,
    destroy: &mut dyn FnMut(i32),
) {
    if has_helper {
        stop();
        while let Some(item) = items.first().copied() {
            items.remove(0);
            destroy(item);
        }
    }
}

/// VA 0049e7b0（部分着地）: 引数が無ければ新規生成し、登録と複写へ進む前段。
pub fn holder_ensure<T>(given: Option<T>, make: &mut dyn FnMut() -> T) -> T {
    match given {
        Some(v) => v,
        None => make(),
    }
}

/// VA 0049e7b0 の残部シーム。
pub fn holder_fill_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049ea60（部分着地）: コピーコンストラクタの複写部。シームが複写値を返す。
pub fn copy_item_value(rest: &mut dyn FnMut() -> i32) -> i32 {
    rest()
}

/// VA 0049eb40（部分着地）: ファイル種別 0x53474452 でなければ false の前段。
pub fn region_file_precheck(has_file: bool, kind: u32) -> bool {
    has_file && kind == 0x53474452
}

/// VA 0049eb40 の残部シーム。
pub fn region_file_rest(rest: &mut dyn FnMut() -> bool) -> bool {
    rest()
}

/// VA 0049ecf0（部分着地）: 相手が型 6 で適用フラグありのときだけ進む前段。
pub fn layer_apply_precheck(has_other: bool, other_kind: i32, apply: i32) -> bool {
    has_other && other_kind == 6 && apply != 0
}

/// VA 0049ecf0 の残部シーム。
pub fn layer_apply_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049eed0（部分着地）: 初期化の後、件数分の配列を確保する前段。
pub fn entries_alloc(count: u32) -> Vec<i32> {
    vec![0; count as usize]
}

/// VA 0049eed0 の残部シーム。
pub fn entries_fill_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049f1b0（部分着地）: プロパティ生成本体。シーム。
pub fn property_create(rest: &mut dyn FnMut() -> Option<i32>) -> Option<i32> {
    rest()
}

/// VA 0049f550（部分着地）: 大域の解放本体。シーム。
pub fn global_release_f550(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049f5b0（部分着地）: 子要素生成と既定テキスト設定。シーム。
pub fn task_init_child(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049f660（部分着地）: コピーコンストラクタの名前複写部。シームが名前を返す。
pub fn name_holder_copy(get_name: &mut dyn FnMut() -> String, set_name: &mut dyn FnMut(&str)) {
    let name = get_name();
    set_name(&name);
}

/// VA 0049f740: 名前変更。ホルダが無ければ true 側へ進まず、現名が非空で
/// 大小無視で一致すれば false、そうでなければ設定して true。
pub fn rename_if_different(
    current: Option<&str>,
    new_name: &str,
    set_name: &mut dyn FnMut(&str),
) -> bool {
    match current {
        None => false,
        Some(cur) => {
            if !cur.is_empty() && cur.eq_ignore_ascii_case(new_name) {
                return false;
            }
            set_name(new_name);
            true
        }
    }
}

/// VA 0049f830（部分着地）: ソース種別 5 かつ有効のときだけ進む前段。
pub fn target_enable_precheck(has_src: bool, src_kind: i32, enable: i32) -> bool {
    has_src && src_kind == 5 && enable != 0
}

/// VA 0049f830 の残部シーム。
pub fn target_enable_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049fb20: キュー排出。件数が正の間、先頭を取り出して現在値へ移し、
/// フラグありで旧値があれば破棄シームを呼ぶ。
pub fn queue_drain(
    queue: &mut Vec<i32>,
    current: &mut Option<i32>,
    flag: bool,
    destroy: &mut dyn FnMut(i32),
) {
    if !queue.is_empty() {
        loop {
            let old = *current;
            let node = queue.remove(0);
            *current = Some(node);
            if flag {
                if let Some(old) = old {
                    destroy(old);
                }
            }
            if queue.is_empty() {
                break;
            }
        }
    }
}

/// VA 0049fb90（部分着地）: リスト複写本体（所有時は複製、キーの重複は破棄）。シーム。
pub fn list_clone_into(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049fd20: 型から生成する工場。type-3 が 0..=4 のときだけ種別シームで生成。
pub fn factory_by_type(kind: i32, make: &mut dyn FnMut(i32) -> Option<i32>) -> Option<i32> {
    let idx = kind - 3;
    if (0..=4).contains(&idx) {
        return make(idx);
    }
    None
}

/// VA 0049ffc0（部分着地）: ファイルと所有者が無ければ false の前段。
pub fn region_load2_precheck(has_file: bool, has_owner: bool) -> bool {
    has_file && has_owner
}

/// VA 0049ffc0 の残部シーム。
pub fn region_load2_rest(rest: &mut dyn FnMut() -> bool) -> bool {
    rest()
}
