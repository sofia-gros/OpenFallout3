//! 第3群: 参照状態・リスト走査・生成系。正典本文の行範囲は行ごとメモに記載。

/// 8 本の引数スロット。
pub type Slots = [usize; 8];

/// フォームと int 値を抽出し (失敗時 false)、対象がありアクタへ変換
/// できれば、状態 worker (フォーム, 0, 0) を呼び、フォームの
/// スクリプト集合にスクリプトが含まれれば false を返す。常時 true
/// (上記該当時と抽出失敗時は false)。
/// 状態 worker はフォームの有無によらず呼ばれる: フォームが無い
/// 場合は null 相当の 0 を渡す。正典ではその直後にフォームの
/// スクリプト集合を null 参照するため当該経路は正典側で落ちる
/// (正典クラッシュとして記録済み)。ここではスクリプト判定 worker
/// へも 0 をそのまま渡し、呼出順序と引数を再現する。
pub fn add_form_state_to_actor(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>, &mut i32) -> bool,
    actor: Option<usize>,
    apply_state: &mut dyn FnMut(usize, usize, i32, i32),
    script_contained: &mut dyn FnMut(usize) -> bool,
) -> bool {
    let mut form: Option<usize> = None;
    let mut _value: i32 = 0;
    if !extract(args, &mut form, &mut _value) {
        return false;
    }
    if let Some(actor) = actor {
        let form_id = form.unwrap_or(0);
        apply_state(actor, form_id, 0, 0);
        if script_contained(form_id) {
            return false;
        }
    }
    true
}

/// 2 本のベクトルを t で線形補間し (u = 1.0f - t、各成分 a*u + b*t、
/// 全て f32)、結果の各成分を double 定数で double 乗算して float へ
/// 格納したベクトルを返す。
pub fn lerp_vector_and_scale(
    a: [f32; 3],
    b: [f32; 3],
    t: f32,
    scale: f64,
) -> [f32; 3] {
    let u = 1.0f32 - t;
    let v = [
        a[0] * u + b[0] * t,
        a[1] * u + b[1] * t,
        a[2] * u + b[2] * t,
    ];
    [
        (v[0] as f64 * scale) as f32,
        (v[1] as f64 * scale) as f32,
        (v[2] as f64 * scale) as f32,
    ]
}

/// 管理対象から所有者を取り (所有者の取得フィールド経由)、所有者の
/// アイテム取得 worker (-1) を呼び、アイテムがあればその子取得
/// worker、子の 2 つの worker (0,0) と (所有者)、所有者のテーブル
/// 0x18 番と 0x20 番 (子)、管理対象の登録 worker (所有者, 1) を順に
/// 呼ぶ。常時 true。
#[allow(clippy::too_many_arguments)]
pub fn attach_owner_item_child(
    owner: usize,
    get_item: &mut dyn FnMut(usize, i32) -> Option<usize>,
    get_child: &mut dyn FnMut(usize) -> usize,
    child_reset: &mut dyn FnMut(usize, i32, i32),
    child_set_owner: &mut dyn FnMut(usize, usize),
    owner_notify_first: &mut dyn FnMut(usize),
    owner_attach: &mut dyn FnMut(usize, usize),
    register: &mut dyn FnMut(usize, i32),
) -> bool {
    if let Some(item) = get_item(owner, -1) {
        let child = get_child(item);
        child_reset(child, 0, 0);
        child_set_owner(child, owner);
        owner_notify_first(owner);
        owner_attach(owner, child);
        register(owner, 1);
    }
    true
}

/// int フラグを抽出し (失敗時 false)、参照があれば: 現在状態 getter
/// (8) で旧状態を読み、フラグが真なら設定 worker (8)、偽なら解除
/// worker (8) を呼び、新状態を読み、追加データの 2 つの更新 worker
/// を順に呼び、旧状態と新状態が違えば管理判定 worker (参照,
/// 0x400000) の結果で変更マーク設定/解除 worker を切り替え、最後に
/// 反映 worker (参照, 新状態, true) を呼ぶ。TLS フラグ時は抽出値を
/// ログ出力する (参照の有無によらない)。常時 true (抽出失敗時 false)。
#[allow(clippy::too_many_arguments)]
pub fn set_reference_default_open(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32) -> bool,
    reference: Option<usize>,
    get_state: &mut dyn FnMut(usize, i32) -> bool,
    set_state: &mut dyn FnMut(usize, i32),
    clear_state: &mut dyn FnMut(usize, i32),
    refresh_extra_first: &mut dyn FnMut(usize),
    refresh_extra_second: &mut dyn FnMut(usize),
    manager_contains: &mut dyn FnMut(usize, u32) -> bool,
    mark_changed: &mut dyn FnMut(usize, u32),
    clear_changed: &mut dyn FnMut(usize, u32),
    apply_state: &mut dyn FnMut(usize, bool, bool),
    tls_debug: bool,
    log: &mut dyn FnMut(i32),
) -> bool {
    let mut open: i32 = 0;
    if !extract(args, &mut open) {
        return false;
    }
    if let Some(reference) = reference {
        let was_open = get_state(reference, 8);
        if open != 0 {
            set_state(reference, 8);
        } else {
            clear_state(reference, 8);
        }
        let is_open = get_state(reference, 8);
        refresh_extra_first(reference);
        refresh_extra_second(reference);
        if was_open != is_open {
            if manager_contains(reference, 0x400000) {
                mark_changed(reference, 0x400000);
            } else {
                clear_changed(reference, 0x400000);
            }
        }
        apply_state(reference, is_open, true);
    }
    if tls_debug {
        log(open);
    }
    true
}

/// 結果へ 0.0 を書き、id と float 強さ (初期値 1.0f) を抽出し
/// (失敗時 false)、大域リストを辿って各要素の効果の id が一致すれば
/// 結果へ 1.0 を書いて走査を止める。最後に結果が非ゼロか否かで
/// 2 つの文字列のどちらかを無条件にログ出力する。常時 true
/// (抽出失敗時のみ false)。
pub fn check_named_effect_active(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32, &mut f32) -> bool,
    items_in_order: &[Option<(usize, i32)>], // (effect, its id)
    result: &mut f64,
    log: &mut dyn FnMut(bool),
) -> bool {
    *result = 0.0;
    let mut id: i32 = 0;
    let mut _strength: f32 = 1.0;
    if !extract(args, &mut id, &mut _strength) {
        return false;
    }
    for item in items_in_order {
        if let Some((_, effect_id)) = item {
            if *effect_id == id {
                *result = 1.0;
                break;
            }
        }
    }
    log(*result != 0.0);
    true
}

/// 対象をアクタへ変換し、変換できれば処理無効フィールドの否定を
/// 結果へ書き (無効なら 0、有効なら 1)、TLS フラグ時は名前と
/// 無効フラグをログ出力する。変換できなければ結果へ書かない。
/// 常時 true。
pub fn report_actor_processing_state(
    actor: Option<usize>,
    processing_disabled: bool,
    actor_name: &mut dyn FnMut(usize) -> String,
    result: &mut f64,
    tls_debug: bool,
    log: &mut dyn FnMut(&str, bool),
) -> bool {
    if let Some(actor) = actor {
        *result = if !processing_disabled { 1.0 } else { 0.0 };
        if tls_debug {
            let name = actor_name(actor);
            log(&name, processing_disabled);
        }
    }
    true
}

/// 新しいタイルとメニューを生成し、タイルの初期化 worker (インタ
/// フェースのフィールド値, 0)、タイル名の設定 (固定文字列, 0)、
/// メニューの接続 worker (タイル, 1)、タイルへのメニュー格納、
/// 通知 worker の順に実行する。常時 true。
pub fn create_player_name_entry_menu(
    interface_field: i32,
    create_tile: &mut dyn FnMut() -> usize,
    create_menu: &mut dyn FnMut() -> usize,
    init_tile: &mut dyn FnMut(usize, i32, i32),
    set_tile_name: &mut dyn FnMut(usize, &str, i32),
    attach: &mut dyn FnMut(usize, usize, i32),
    store_menu: &mut dyn FnMut(usize, usize),
    notify: &mut dyn FnMut(),
) -> bool {
    let tile = create_tile();
    let menu = create_menu();
    init_tile(tile, interface_field, 0);
    set_tile_name(tile, "Player Name Entry Menu", 0);
    attach(menu, tile, 1);
    store_menu(tile, menu);
    notify();
    true
}

/// 名前が空でなくパラメータがある場合のみ名前を抽出し (失敗時
/// false)、対象オブジェクトがあれば名前で分岐する LOD 切替を行う:
/// 空名か "all" で全フラグ、"water"、"land"、"trees"、"objects" か
/// "buildings" で個別フラグ (比較は独立した if の連続で、ログ出力も
/// その都度)。全フラグが偽なら無効パラメータをログ出力して true。
/// そうでなければ trees・land・objects・water の順に、対応する
/// 大域/対象があればそのカリング状態を反転させる。対象が無ければ
/// 何もしない。常時 true (抽出失敗時のみ false)。
#[allow(clippy::too_many_arguments)]
pub fn toggle_lod_by_name(
    params_present: bool,
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut String) -> bool,
    object_present: bool,
    trees_node: Option<&mut bool>,
    land_node: Option<&mut bool>,
    objects_node: Option<&mut bool>,
    water_node: Option<&mut bool>,
    log: &mut dyn FnMut(u8),
) -> bool {
    let mut name = String::new();
    if params_present && !extract(args, &mut name) {
        return false;
    }
    if object_present {
        let mut objects = false;
        let mut trees = false;
        let mut land = false;
        let mut water = false;
        if name.is_empty() || name == "all" {
            log(0);
            objects = true;
            trees = true;
            land = trees;
            water = trees;
        }
        if name == "water" {
            log(1);
            water = true;
        }
        if name == "land" {
            log(2);
            land = true;
        }
        if name == "trees" {
            log(3);
            trees = true;
        }
        if name == "objects" || name == "buildings" {
            log(4);
            objects = true;
        }
        if !water && !land && !trees && !objects {
            log(5);
            return true;
        }
        if let (Some(node), true) = (trees_node, trees) {
            *node = !*node;
        }
        if let (Some(node), true) = (land_node, land) {
            *node = !*node;
        }
        if let (Some(node), true) = (objects_node, objects) {
            *node = !*node;
        }
        if let (Some(node), true) = (water_node, water) {
            *node = !*node;
        }
    }
    true
}

/// 3 つの int フラグ (初期値はいずれも 0) を抽出し (失敗時 false)、
/// 対象がありアクタへ変換でき、その処理オブジェクトがあれば:
/// オブジェクト取得 worker で対象オブジェクトを取り、3 フラグの
/// いずれかが真なら変換定数で、そうでなければ 1.0f で適用 worker
/// を呼び、処理オブジェクトの worker へ (第3フラグ, 第2フラグ,
/// 第1フラグ) の順で渡す。抽出順は (第3, 第2, 第1) の格納順。
/// 常時 true (抽出失敗時のみ false)。
#[allow(clippy::too_many_arguments)]
pub fn apply_actor_collision_flags(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32, &mut i32, &mut i32) -> bool,
    actor: Option<usize>,
    has_process: bool,
    get_object: &mut dyn FnMut(usize) -> usize,
    converted_constant: f32,
    apply: &mut dyn FnMut(usize, usize, f32),
    process_apply: &mut dyn FnMut(bool, bool, bool),
) -> bool {
    let mut third: i32 = 0;
    let mut second: i32 = 0;
    let mut first: i32 = 0;
    if !extract(args, &mut third, &mut second, &mut first) {
        return false;
    }
    if let Some(actor) = actor {
        if has_process {
            let object = get_object(actor);
            let flag_third = third != 0;
            let flag_second = second != 0;
            let flag_first = first != 0;
            if flag_third || flag_second || flag_first {
                apply(actor, object, converted_constant);
            } else {
                apply(actor, object, 1.0);
            }
            process_apply(flag_third, flag_second, flag_first);
        }
    }
    true
}

/// 引数の保持オブジェクトが無ければ戻る。種別判定で対象種別で
/// なければ戻る。引数の値をスナップショットへ書き (保持参照経由)、
/// 内部オブジェクトがあればその設定 worker へスナップショット値を
/// 渡し、内部オブジェクトを再読して結果取得 worker を呼び、結果が
/// あればそのテーブル 3 番 worker へ引数の値を渡す。戻り値なし。
pub fn forward_typed_parameter(
    holder_object: Option<usize>,
    is_kind: bool,
    snapshot: &mut f32,
    parameter_value: f32,
    inner: Option<usize>,
    inner_again: &mut dyn FnMut() -> Option<usize>,
    set_inner: &mut dyn FnMut(usize, f32),
    get_result: &mut dyn FnMut(usize) -> Option<usize>,
    apply_result: &mut dyn FnMut(usize, f32),
) {
    let object = match holder_object {
        None => return,
        Some(object) => object,
    };
    let _ = object;
    if !is_kind {
        return;
    }
    *snapshot = parameter_value;
    if let Some(inner) = inner {
        set_inner(inner, *snapshot);
    }
    if let Some(inner) = inner_again() {
        if let Some(result) = get_result(inner) {
            apply_result(result, parameter_value);
        }
    }
}

/// 引数をアクタへ変換する (抽出より前)。名前を抽出し (失敗時
/// false)、アクタとそのコントローラがあればフォーム検索し、アクタ
/// 種別へ変換できれば: 処理オブジェクトがあり、その現在パッケージ
/// 系の早期 return 条件 (処理の欠落判定、現在の idle 一致、欠落時の
/// パッケージ不在、種別 3 パッケージのサブ条件) を順に確認し、
/// コントローラがあれば idle 再生 worker とフラグ設定 worker (0x80)
/// を呼び、TLS フラグ時は idle 情報をログ出力する。常時 true
/// (抽出失敗時のみ false、早期 return も true)。
#[allow(clippy::too_many_arguments)]
pub fn play_idle_for_actor(
    actor: Option<usize>,
    has_controller: bool,
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut String) -> bool,
    find_idle: &mut dyn FnMut(&str) -> Option<usize>,
    process: Option<usize>,
    process_missing: &mut dyn FnMut(usize) -> bool,
    current_idle: &mut dyn FnMut(usize) -> Option<usize>,
    package_blocks: &mut dyn FnMut(usize) -> bool,
    play: &mut dyn FnMut(usize),
    set_flags: &mut dyn FnMut(i32),
    tls_debug: bool,
    log: &mut dyn FnMut(usize),
) -> bool {
    let mut name = String::new();
    if !extract(args, &mut name) {
        return false;
    }
    if let Some(_actor) = actor {
        if has_controller {
            if let Some(idle) = find_idle(&name) {
                if let Some(process) = process {
                    let mut missing = false;
                    if process_missing(process) {
                        missing = true;
                    }
                    if current_idle(process) == Some(idle) {
                        return true;
                    }
                    if missing && package_blocks(process) {
                        // パッケージ不在、または種別 3 でサブが無いか
                        // サブのフィールドが非ゼロの時にここへ来る。
                        return true;
                    }
                    if has_controller {
                        play(idle);
                        set_flags(0x80);
                    }
                    if tls_debug {
                        log(idle);
                    }
                }
            }
        }
    }
    true
}

/// サイズ (y, x の順に抽出、初期値はいずれも -1.0f) を抽出し
/// (失敗時 false)、両成分が非ゼロなら: 負以下の成分を 50.0f へ直し、
/// レンダラの位置とカメラの回転行列を読み、回転行列へ 1.5707963f の
/// 回転を合成し、効果オブジェクトを生成して管理リストへ追加する。
/// どちらかがゼロなら管理リストの消去 worker を呼ぶ。常時 true
/// (抽出失敗時のみ false)。
#[allow(clippy::too_many_arguments)]
pub fn spawn_or_clear_ground_effect(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut f32, &mut f32) -> bool,
    position: [f32; 3],
    camera_rotation: usize,
    make_turn: &mut dyn FnMut(f32) -> usize,
    compose: &mut dyn FnMut(usize, usize) -> usize,
    create_effect: &mut dyn FnMut([f32; 3], [f32; 2], usize) -> usize,
    add_effect: &mut dyn FnMut(usize),
    clear_effects: &mut dyn FnMut(),
) -> bool {
    let mut size_y: f32 = -1.0;
    let mut size_x: f32 = -1.0;
    if !extract(args, &mut size_y, &mut size_x) {
        return false;
    }
    if size_x != 0.0 && size_y != 0.0 {
        if size_x <= 0.0 {
            size_x = 50.0;
        }
        if size_y <= 0.0 {
            size_y = 50.0;
        }
        let turn = make_turn(1.5707963);
        let rotation = compose(camera_rotation, turn);
        let effect = create_effect(position, [size_x, size_y], rotation);
        add_effect(effect);
    } else {
        clear_effects();
    }
    true
}

/// リスト走査と書式出力の共通本体: ノードを辿り (次ノードは要素処理
/// より前に読み取る)、各要素について 260 バイトのバッファをゼロ
/// 埋めし、要素の文字列 worker の結果を 259 バイトまでコピーし、
/// 区切り線、要素の数値 3 つ (名前テーブル経由の名前を含む)、
/// フォームのテキスト (無ければ空文字列)、バッファの順にログ出力
/// する。リスト構築 worker の引数だけが呼び出し行ごとに違う。
pub struct DumpItem {
    pub source_text: String,
    pub count: i32,
    pub name_index: i32,
    pub value: i32,
    pub form_text: Option<String>,
}

pub fn dump_list_items(
    items_in_order: &[DumpItem],
    name_at: &mut dyn FnMut(i32) -> Option<String>,
    log_line: &mut dyn FnMut(),
    log_values: &mut dyn FnMut(i32, Option<&str>, i32),
    log_text: &mut dyn FnMut(&str),
) {
    for item in items_in_order {
        let mut buffer = [0u8; 260];
        let source = item.source_text.as_bytes();
        let take = source.len().min(259);
        buffer[..take].copy_from_slice(&source[..take]);
        log_line();
        let name = name_at(item.name_index);
        log_values(item.count, name.as_deref(), item.value);
        log_text(item.form_text.as_deref().unwrap_or(""));
        let end = buffer.iter().position(|&b| b == 0).unwrap_or(260);
        log_text(std::str::from_utf8(&buffer[..end]).unwrap_or(""));
    }
}

/// int 値を抽出し (失敗時 false)、値の非ゼロをフラグとしてリスト
/// 構築 worker (リスト, 0, フラグ, 0, 0) を呼び、共通本体で出力する。
pub fn dump_list_by_flag(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32) -> bool,
    build: &mut dyn FnMut(i32, bool, i32, i32, i32) -> Vec<DumpItem>,
    name_at: &mut dyn FnMut(i32) -> Option<String>,
    log_line: &mut dyn FnMut(),
    log_values: &mut dyn FnMut(i32, Option<&str>, i32),
    log_text: &mut dyn FnMut(&str),
) -> bool {
    let mut value: i32 = 0;
    if !extract(args, &mut value) {
        return false;
    }
    let flag = value != 0;
    let items = build(0, flag, 0, 0, 0);
    dump_list_items(&items, name_at, log_line, log_values, log_text);
    true
}

/// 結果ポインタを抽出し (失敗時 false)、リスト構築 worker
/// (リスト, 結果, 0, 0, 0) を呼び、共通本体で出力する。
pub fn dump_list_by_result(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>) -> bool,
    build: &mut dyn FnMut(Option<usize>, i32, i32, i32) -> Vec<DumpItem>,
    name_at: &mut dyn FnMut(i32) -> Option<String>,
    log_line: &mut dyn FnMut(),
    log_values: &mut dyn FnMut(i32, Option<&str>, i32),
    log_text: &mut dyn FnMut(&str),
) -> bool {
    let mut result: Option<usize> = None;
    if !extract(args, &mut result) {
        return false;
    }
    let items = build(result, 0, 0, 0);
    dump_list_items(&items, name_at, log_line, log_values, log_text);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lerp_midpoint_and_double_scale() {
        let out = lerp_vector_and_scale([0.0, 2.0, -2.0], [2.0, 2.0, 2.0], 0.5, 0.5);
        assert_eq!(out, [0.5, 1.0, 0.0]);
    }

    #[test]
    fn effect_scan_stops_at_first_match() {
        let mut result = 9.0;
        let mut logs = Vec::new();
        let items = [Some((1usize, 7i32)), Some((2usize, 7i32))];
        assert!(check_named_effect_active(
            &[0; 8],
            &mut |_, id, s| {
                *id = 7;
                *s = 2.0;
                true
            },
            &items,
            &mut result,
            &mut |v| logs.push(v),
        ));
        assert_eq!(result, 1.0);
        assert_eq!(logs, vec![true]);
    }

    #[test]
    fn lod_all_sets_all_flags_and_toggles_present_nodes() {
        let mut trees = false;
        let mut land = true;
        assert!(toggle_lod_by_name(
            true,
            &[0; 8],
            &mut |_, n| {
                *n = "all".to_string();
                true
            },
            true,
            Some(&mut trees),
            Some(&mut land),
            None,
            None,
            &mut |_| {},
        ));
        assert!(trees);
        assert!(!land);
    }

    #[test]
    fn lod_invalid_name_returns_true_without_toggle() {
        let mut trees = false;
        let mut codes = Vec::new();
        assert!(toggle_lod_by_name(
            true,
            &[0; 8],
            &mut |_, n| {
                *n = "bogus".to_string();
                true
            },
            true,
            Some(&mut trees),
            None,
            None,
            None,
            &mut |c| codes.push(c),
        ));
        assert!(!trees);
        assert_eq!(codes, vec![5]);
    }

    #[test]
    fn default_open_change_marks_when_manager_contains() {
        let state = std::cell::Cell::new(false);
        let mut marked = Vec::new();
        assert!(set_reference_default_open(
            &[0; 8],
            &mut |_, o| {
                *o = 1;
                true
            },
            Some(3),
            &mut |_, _| state.get(),
            &mut |_, _| state.set(true),
            &mut |_, _| state.set(false),
            &mut |_| {},
            &mut |_| {},
            &mut |_, _| true,
            &mut |r, m| marked.push((r, m)),
            &mut |_, _| {},
            &mut |_, _, _| {},
            false,
            &mut |_| {},
        ));
        assert_eq!(marked, vec![(3, 0x400000)]);
    }

    #[test]
    fn form_state_called_even_when_form_missing() {
        // フォームが無い経路でも状態 worker は (アクタ, 0, 0, 0) で
        // 呼ばれ、スクリプト判定へも 0 が渡る。
        let calls = std::cell::RefCell::new(Vec::new());
        assert!(add_form_state_to_actor(
            &[0; 8],
            &mut |_, f, v| {
                *f = None;
                *v = 0;
                true
            },
            Some(9),
            &mut |a, f, x, y| calls.borrow_mut().push((a, f, x, y)),
            &mut |f| {
                assert_eq!(f, 0);
                false
            },
        ));
        assert_eq!(*calls.borrow(), vec![(9, 0, 0, 0)]);
    }

    #[test]
    fn collision_partial_extract_keeps_zero_defaults() {
        // 抽出が第3フラグだけを書いた場合、残りは初期値 0 のまま
        // 処理 worker へ渡る。
        let mut seen: Vec<(bool, bool, bool)> = Vec::new();
        assert!(apply_actor_collision_flags(
            &[0; 8],
            &mut |_, a, _, _| {
                *a = 1;
                true
            },
            Some(1),
            true,
            &mut |_| 2,
            0.25,
            &mut |_, _, _| {},
            &mut |a, b, c| seen.push((a, b, c)),
        ));
        assert_eq!(seen, vec![(true, false, false)]);
    }

    #[test]
    fn collision_flags_all_zero_uses_one() {
        let mut used = 0.0f32;
        assert!(apply_actor_collision_flags(
            &[0; 8],
            &mut |_, a, b, c| {
                *a = 0;
                *b = 0;
                *c = 0;
                true
            },
            Some(1),
            true,
            &mut |_| 2,
            0.25,
            &mut |_, _, v| used = v,
            &mut |_, _, _| {},
        ));
        assert_eq!(used, 1.0);
    }
}
