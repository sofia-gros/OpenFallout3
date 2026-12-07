//! B007 ドラフト (その4): フォーム参照解決・補間器・アニメーションキーなど。

/// リスト要素 (参照解決用)。
#[derive(Debug, Clone, PartialEq)]
pub struct ResolveNode {
    /// 要素 (フォーム ID、解決後はポインタトークン)。
    pub item: u32,
    /// 次要素のインデックス。None は終端。
    pub next: Option<usize>,
}

/// 参照リストの種類 (呼び出し側ごとの簿記呼び出しが異なる)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolveListKind {
    /// 頭部パーツ一覧: 本体の先頭でテクスチャ交換簿記を呼ぶ。
    HeadParts,
    /// メモ一覧: 本体の末尾でサウンド簿記を呼ぶ。
    NoteEntries,
}

/// 参照リストの解決。
///
/// トレース: 初期化済みなら何もしない。頭部パーツ側は先頭で
/// テクスチャ交換の簿記呼び出しを行う。リストを辿り、各要素の ID を
/// 変換してフォームを引く。見つかれば要素へ書き戻して前進する。
/// 見つからなければ警告し、前要素があれば前要素経由で要素を取り除き
/// 前要素の次へ進み、前要素が無ければ先頭を取り除く (次要素は
/// 呼び出し側で再取得されるため、ここでは除去のみ記録する)。
/// メモ側は末尾でサウンドの簿記呼び出しを行う。
/// 最後に初期化フラグ (1) を立てる。
/// 戻り値は (除去された要素の ID 列, 警告された ID 列)。
/// 簿記呼び出しは `events` へ "tex_swap" / "sounds" として記録する。
pub fn resolve_reference_list(
    kind: ResolveListKind,
    initialized: bool,
    nodes: &mut Vec<ResolveNode>,
    mut convert: impl FnMut(u32) -> u32,
    mut lookup: impl FnMut(u32) -> Option<u32>,
    events: &mut Vec<&'static str>,
) -> (Vec<u32>, Vec<u32>) {
    let mut removed = Vec::new();
    let mut warned = Vec::new();
    if initialized {
        return (removed, warned);
    }
    if kind == ResolveListKind::HeadParts {
        events.push("tex_swap");
    }
    let mut index = Some(0usize);
    let mut previous: Option<usize> = None;
    while let Some(i) = index {
        if nodes.is_empty() || i >= nodes.len() {
            break;
        }
        let raw = nodes[i].item;
        let id = convert(raw);
        match lookup(id) {
            Some(form) => {
                nodes[i].item = form;
                previous = Some(i);
                index = nodes[i].next;
            }
            None => {
                warned.push(id);
                removed.push(raw);
                let next = nodes[i].next;
                nodes.remove(i);
                // 削除後は同じ位置に次の要素が来る。前要素がある場合は
                // 前要素の次が現在位置になるため、位置は据え置く。
                let _ = previous;
                index = if nodes.is_empty() { None } else if i < nodes.len() { Some(i) } else { next.map(|_| i) };
                if index == Some(i) && i >= nodes.len() {
                    index = None;
                }
            }
        }
    }
    if kind == ResolveListKind::NoteEntries {
        events.push("sounds");
    }
    (removed, warned)
}

/// 単一参照の解決 (音声/話題/話者など)。
///
/// トレース: 現在値があれば ID へ変換して引き、結果を書き戻す。
/// 引けなければ警告する。現在値が無ければ何もしない。
pub fn resolve_single_reference(
    current: Option<u32>,
    mut convert: impl FnMut(u32) -> u32,
    mut lookup: impl FnMut(u32) -> Option<u32>,
    warned: &mut Vec<u32>,
) -> Option<u32> {
    let raw = current?;
    let id = convert(raw);
    let form = lookup(id);
    if form.is_none() {
        warned.push(id);
    }
    form
}

/// 衝突オブジェクト数え上げのディスパッチ。
///
/// トレース: オブジェクトがあり、有効フラグ (プロパティのフラグ & 2)
/// が立っていれば処理済みにして走査を呼ぶ。結果は処理済みかどうか。
pub fn count_collision_objects(
    has_object: bool,
    property_flags: Option<u32>,
    events: &mut Vec<&'static str>,
) -> bool {
    let mut handled = false;
    if has_object {
        let enabled = property_flags.map_or(0, |f| f & 2) != 0;
        if enabled {
            handled = true;
            events.push("traverse");
        }
    }
    handled
}

/// 四元数の角度取得。
///
/// トレース: 角度 = acos(|w|) を 2 倍する。acos は入力の絶対値が
/// 1 以上なら (正なら 0、負なら π) にクランプする。
pub fn quaternion_angle(w: f32) -> f32 {
    let magnitude = w.abs();
    // クランプ判定の引数は絶対値適用後の角度であり、1 以上では
    // 常に正側 (0) になる。
    let clamped = if magnitude >= 1.0 {
        0.0
    } else {
        magnitude.acos()
    };
    clamped * 2.0
}

/// 数え上げコンテキスト付きの有効化ディスパッチ。
///
/// トレース: オブジェクトがあり (強制か有効) なら結果を真にし、
/// コンテキスト (現在 = 0, 再帰 = 引数, フラグ = 5, 値, 選択肢) を
/// 組み立て、コールバックがあれば呼ぶ。
pub fn dispatch_with_count_context(
    has_object: bool,
    force: bool,
    enabled: bool,
    recurse: bool,
    value: i32,
    option: bool,
    has_callback: bool,
    events: &mut Vec<String>,
) -> bool {
    let mut result = false;
    if has_object && (force || enabled) {
        result = true;
        events.push(format!("context:0,{recurse},5,{value},{option}"));
        if has_callback {
            events.push("callback".to_string());
        }
    }
    result
}

/// ローカル一時オブジェクトを使う転送。
///
/// トレース: ローカル一時オブジェクトを作り、(a1, そのアドレス相当,
/// a2, 0) で呼び出し先 (継ぎ目 `call`) を呼び、その結果をそのまま
/// 返す。継ぎ目へは (a1, a2, 0) を渡す (一時オブジェクトは内部)。
pub fn forward_with_local(
    a1: u32,
    a2: u32,
    events: &mut Vec<String>,
    mut call: impl FnMut(u32, u32, u32) -> i32,
) -> i32 {
    events.push(format!("forward:{a1},{a2},0"));
    call(a1, a2, 0)
}

/// 材料参照の解決。
///
/// トレース: ID をファイル変換して引き、境界オブジェクトへ変換する。
/// 引けなければ、所有者があればその述語で警告先を切り替え、
/// 所有者が無ければ汎用警告。最後に所有オブジェクトがあれば
/// 後段処理へ渡す。
pub fn resolve_ingredient(
    ingredient: u32,
    file_index: i32,
    mut convert: impl FnMut(&mut u32, i32),
    mut lookup: impl FnMut(u32) -> Option<u32>,
    owner: Option<(bool, u32)>,
    has_target: bool,
    events: &mut Vec<String>,
) -> Option<u32> {
    let mut form_id = ingredient;
    convert(&mut form_id, file_index);
    let resolved = lookup(form_id);
    if resolved.is_none() {
        match owner {
            Some((predicate, field)) => {
                if predicate {
                    events.push(format!("warn_a:{form_id}"));
                } else {
                    events.push(format!("warn_b:{form_id},{field}"));
                }
            }
            None => events.push(format!("warn_c:{form_id}")),
        }
    }
    if has_target {
        events.push("forward_target".to_string());
    }
    resolved
}

/// スクリプト名表の検証。
///
/// トレース: 関数表の件数が 0x1238 でなければ警告文 1 を、
/// コマンド表の件数が 0x1cc でなければ警告文 2 を出す。
/// 最後に自分自身 (this) を返す。`this_token` はその不透明トークン。
pub fn validate_script_name_tables(
    this_token: u32,
    function_count: u32,
    command_count: u32,
    warnings: &mut Vec<&'static str>,
) -> u32 {
    if function_count != 0x1238 {
        warnings.push("The script function list doesn't have all the names filled in.\r\n");
    }
    if command_count != 0x1cc {
        warnings.push("The script console-command list doesn't have all the names filled in.\r\n");
    }
    this_token
}

/// テクスチャ名の検証と設定。
///
/// トレース: 名前が空文字列番兵と同一ポインタなら false。
/// テクスチャが無ければ false。ファイル名が番兵なら名前に設定する。
/// そうでなく名前とファイル名が異なるポインタなら false。
/// 最後は後段判定 (継ぎ目 `forward_check`) の結果をそのまま返す。
pub fn validate_texture_name(
    name_ptr: usize,
    empty_sentinel: usize,
    texture: Option<(usize, bool)>,
    events: &mut Vec<&'static str>,
    mut forward_check: impl FnMut() -> bool,
) -> bool {
    if name_ptr == empty_sentinel {
        return false;
    }
    let Some((file_name_ptr, _)) = texture else { return false };
    if file_name_ptr == empty_sentinel {
        events.push("set_name");
    } else if name_ptr != file_name_ptr {
        return false;
    }
    events.push("forward_check");
    forward_check()
}

/// ジオメトリ木への値の蓄積 (再帰)。
///
/// トレース: オブジェクトが無ければ戻る。ジオメトリならプロパティ
/// 2 と 3 を取得し、両方あり、第 2 のフラグに 0x20000000 があれば
/// 第 1 へ値を書き込みカウントを増やす。ジオメトリでなければ
/// シーンノード化し、子を順に再帰する。
pub struct GeometryNode {
    /// ジオメトリかどうか。
    pub is_geometry: bool,
    /// プロパティ 2 のフラグ (無ければ None)。
    pub property2: Option<u32>,
    /// プロパティ 3 のフラグ (無ければ None)。
    pub property3: Option<u32>,
    /// 子ノード。
    pub children: Vec<GeometryNode>,
    /// 蓄積カウント。
    pub count: u32,
    /// 蓄積された値。
    pub stored: f32,
}

/// 値の蓄積の本体。
pub fn accumulate_geometry_value(node: &mut GeometryNode, value: f32) {
    if node.is_geometry {
        if let (Some(_), Some(flags3)) = (node.property2, node.property3) {
            if flags3 & 0x2000_0000 != 0 {
                node.stored = value;
                node.count += 1;
            }
        }
        return;
    }
    for child in node.children.iter_mut() {
        accumulate_geometry_value(child, value);
    }
}

/// 範囲内の全要素へ値を適用する。
pub fn apply_to_range(items: &mut [i32], value: i32) {
    for item in items.iter_mut() {
        *item = value;
    }
}

/// 3 引数の素通し転送。
pub fn forward_three_args(a: i32, b: i32, c: i32, events: &mut Vec<(i32, i32, i32)>) {
    events.push((a, b, c));
}

/// 補間アイテム。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BlendItem {
    /// 重み。
    pub weight: f32,
    /// 正規化重み。
    pub normalized_weight: f32,
    /// 優先度。
    pub priority: i32,
    /// イーズスピナー。
    pub ease_spinner: f32,
    /// 最終評価時刻。
    pub last_evaluation_time: f32,
    /// 補間器トークン (0 は無し)。
    pub interpolator: u32,
}

/// ブレンド配列の増加。
///
/// トレース: 増加量セルが 0 なら false。新サイズ = 現在 + 増加量で、
/// 4 未満なら 4。新配列へ旧要素をコピーし、旧配列を破棄して
/// 差し替える。結果は true。
pub fn grow_blend_array(
    items: &mut Vec<BlendItem>,
    grow_amount: u8,
) -> bool {
    if grow_amount == 0 {
        return false;
    }
    let mut new_size = items.len() + grow_amount as usize;
    if new_size < 4 {
        new_size = 4;
    }
    let mut new_items = vec![BlendItem::default(); new_size];
    new_items[..items.len()].copy_from_slice(items);
    *items = new_items;
    true
}

/// スロット状態のチャネル更新。
///
/// トレース (複合種別): 3 チャネルについて、データ・種別・バッファを
/// 保存し、データがあれば再帰更新して結果を書き戻し、バッファと
/// データと種別を復元し、補助フィールドを 0 と stride 表の値にする。
pub fn update_slot_channels(
    data: &mut [u32; 3],
    kinds: &mut [i32; 3],
    buffers: &mut [u32; 3],
    aux: &mut [u32; 3],
    strides: &mut [u8; 3],
    stride_table: &[u8],
    mut recurse: impl FnMut(usize, &mut u32, &mut i32),
) {
    for idx in 0..3 {
        let mut saved_buffer = buffers[idx];
        let kind = kinds[idx];
        if data[idx] != 0 {
            recurse(idx, &mut saved_buffer, &mut kinds[idx]);
            data[idx] = kinds[idx] as u32;
        }
        buffers[idx] = saved_buffer;
        kinds[idx] = kind;
        aux[idx] = 0;
        strides[idx] = stride_table[kind as usize];
    }
}

/// 範囲内のキー数え上げ。
///
/// トレース: ストライド間隔で値を読み、最小値未満でない値について
/// 最大値超過なら打ち切り、そうでなければ数える。
/// 最小値未満の値は数えず、打ち切りもしない。
pub fn count_keys_in_range(
    data: &[f32],
    stride_floats: usize,
    count: usize,
    min: f32,
    max: f32,
) -> usize {
    let mut found = 0usize;
    for i in 0..count {
        let value = data[i * stride_floats];
        if !(value < min) {
            if value > max {
                break;
            }
            found += 1;
        }
    }
    found
}

