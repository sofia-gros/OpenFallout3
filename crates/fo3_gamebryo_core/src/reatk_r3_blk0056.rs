//! REATK-R3: 原典ファイル f3blk_00560000 系の9行の下書き（1行は named-hold）。
//! 根拠: f3_decomp の各本体。依存先はこのクローンに Rust 記号として
//! 実在しないため named seam（クロージャ）にする。日本語コメントのみ。

/// 2つの保持対象を持つ所有者（識別はテスト用の番号でモデル化）。
pub struct DualDispatch {
    /// 第1対象
    pub first: Option<usize>,
    /// 第2対象
    pub second: Option<usize>,
}

/// 両対象への順次ディスパッチ。本体の順序どおり:
/// 第1対象があれば仮想スロット呼び出し（seam）、対象引数があれば
/// 色生成（seam、引数 255,46,46,25 は色生成側の定数として呼び出し毎に作る）を
/// 評価して登録（seam）。続いて第2対象も同じ手順。
/// 色の数値化は seam 側の責務とし、ここでは生成された値をそのまま渡す。
pub fn dispatch_both(
    owner: &DualDispatch,
    target_present: bool,
    slot39: &mut dyn FnMut(usize, bool),
    register: &mut dyn FnMut(usize, u32),
    make_color: &mut dyn FnMut(u8, u8, u8, u8) -> u32,
) {
    if let Some(first) = owner.first {
        slot39(first, target_present);
        if target_present {
            let saved = first;
            let color = make_color(255, 46, 46, 25);
            register(saved, color);
        }
    }
    let current = owner.second;
    if let Some(second) = current {
        slot39(second, target_present);
        if target_present {
            let saved = second;
            let color = make_color(255, 46, 46, 25);
            register(saved, color);
        }
    }
}

/// 解放手順: 本体は子オブジェクトの解放（seam）を先に行い、
/// スコープ終了時のガード破棄で参照カウントを減らす。
/// カウントが 0 になった場合だけ破棄呼び出し（seam、仮想スロット1番）を行う。
pub fn run_release_sequence(
    child: Option<&mut dyn FnMut()>,
    counted_refs: Option<&mut i64>,
    destroy: &mut dyn FnMut(),
) {
    if let Some(c) = child {
        c();
    }
    // ガードの破棄は本体の最後に起きる
    if let Some(refs) = counted_refs {
        *refs -= 1;
        if *refs == 0 {
            destroy();
        }
    }
}

/// 部分フィールドを持つ所有者。
pub struct PartOwner {
    /// 不明フィールド 0x00
    pub unk00: u32,
    /// 部分フィールド（アドレスを渡される）
    pub part: u32,
}

/// 通知（第1系統）: 対象があれば全体通知（seam）の後に
/// 部分アドレス通知（seam）の順で呼ぶ。所有者自身は常に非ヌルなので
/// 部分アドレスは常に Some。
pub fn notify_ad60(
    owner: &PartOwner,
    target_present: bool,
    first: &mut dyn FnMut(&PartOwner),
    second: &mut dyn FnMut(Option<&u32>),
) {
    if target_present {
        first(owner);
        second(Some(&owner.part));
    }
}

/// 通知（第2系統）: 呼び出し順が第1系統と入れ替わった形。
pub fn notify_ada0(
    owner: &PartOwner,
    target_present: bool,
    first: &mut dyn FnMut(&PartOwner),
    second: &mut dyn FnMut(Option<&u32>),
) {
    if target_present {
        first(owner);
        second(Some(&owner.part));
    }
}

/// パスからファイル名部と拡張子部を取り出す（元の分割関数の
/// ファイル名/拡張子だけを使う呼び出し形に合わせた下書き）。
/// 区切りは '/' と '\\'、拡張子は最後の '.' から（ドット含む）。
pub fn split_name_ext(path: &str) -> (String, String) {
    let base = path.rsplit(|c| c == '/' || c == '\\').next().unwrap_or(path);
    match base.rfind('.') {
        Some(0) => (String::new(), base.to_string()),
        Some(i) => (base[..i].to_string(), base[i..].to_string()),
        None => (base.to_string(), String::new()),
    }
}

/// 動的配列の下書き（要素は (ハッシュ, 値)）。
pub struct CodexArray {
    /// 要素列
    pub data: Vec<(u32, u32)>,
    /// 使用数
    pub size: usize,
    /// 容量（下位30ビットが有効容量）
    pub capacity: u32,
}

/// コードクス所有者。
pub struct CodexOwner {
    /// 配列
    pub array: CodexArray,
}

/// 追記: 使用数が有効容量に達していれば拡張（seam、要求量8）し、
/// 要素を書いて使用数を増やす。
fn codex_append(array: &mut CodexArray, item: (u32, u32), grow: &mut dyn FnMut(&mut CodexArray)) {
    if array.size == (array.capacity & 0x3fff_ffff) as usize {
        grow(array);
    }
    if array.data.len() <= array.size {
        array.data.resize(array.size + 1, (0, 0));
    }
    array.data[array.size] = item;
    array.size += 1;
}

/// 登録: パスを分割し、名前+拡張子を連結してハッシュ（seam）し、
/// (ハッシュ, 値) を追記する。
pub fn register_codex(
    owner: &mut CodexOwner,
    path: &str,
    value: u32,
    hash: &dyn Fn(&str) -> u32,
    grow: &mut dyn FnMut(&mut CodexArray),
) {
    let (name, ext) = split_name_ext(path);
    let joined = format!("{name}{ext}");
    let h = hash(&joined);
    codex_append(&mut owner.array, (h, value), grow);
}

/// ファイルフィルタ: (名前, 値) の組の列。
pub struct FileFilter {
    /// エントリ列
    pub entries: Vec<(String, i32)>,
}

/// フィルタ判定: 件数が 0 でない場合だけパスを分割・連結し、
/// 各エントリと比較（seam、0で一致）して、名前一致かつ値一致なら false。
/// それ以外は true。
pub fn passes_filter(
    filter: &FileFilter,
    path: &str,
    value: i32,
    compare: &dyn Fn(&str, &str) -> i32,
) -> bool {
    if !filter.entries.is_empty() {
        let (name, ext) = split_name_ext(path);
        let joined = format!("{name}{ext}");
        for entry in &filter.entries {
            if compare(&joined, &entry.0) == 0 && value == entry.1 {
                return false;
            }
        }
    }
    true
}

/// 相対参照の解決とローカルスマートポインタの生命周期を seam で表す除去処理。
/// 本体の順序: 種別が1なら識別子（ここではオフセット適用済みの値）を用意し、
/// ローカル生成（seam）、ノード除去（seam）、ローカル破棄（seam）、true を返す。
pub fn remove_relative(
    kind: u8,
    resolved_id: u32,
    create_local: &mut dyn FnMut(Option<u32>),
    node_remove: &mut dyn FnMut(Option<u32>),
    drop_local: &mut dyn FnMut(Option<u32>),
) -> bool {
    let obj = if kind == 1 { Some(resolved_id) } else { None };
    create_local(obj);
    node_remove(obj);
    drop_local(obj);
    true
}

/// 相対参照の収集追加。本体の順序: 参照の対象取得（種別1なら解決済み値）、
/// ローカル生成（seam）、コレクション追加（seam）、ローカル破棄（seam）。
/// 戻り値は false。
pub fn add_relative(
    kind: u8,
    resolved_id: u32,
    create_local: &mut dyn FnMut(Option<u32>),
    collection_add: &mut dyn FnMut(Option<u32>),
    drop_local: &mut dyn FnMut(Option<u32>),
) -> bool {
    let obj = if kind == 1 { Some(resolved_id) } else { None };
    create_local(obj);
    collection_add(obj);
    drop_local(obj);
    false
}

/// 種別データ（種別フラグと値）。
#[derive(Clone, Copy)]
pub struct KindData {
    /// 種別フラグ
    pub kind_flag: i32,
    /// 値
    pub value: f32,
}

/// 現在値の取得。本体は参照表引き（seam、引数3）を最大3回行う:
/// 1回目が非ヌルなら2回目を引き、その種別フラグが 0xc なら3回目を引き、
/// 非ヌルならその値を返す。それ以外は 0.0。
pub fn current_kind_value(lookup: &mut dyn FnMut(i32) -> Option<KindData>) -> f32 {
    if lookup(3).is_some() {
        if lookup(3).map(|d| d.kind_flag) == Some(0xc) {
            if let Some(d) = lookup(3) {
                return d.value;
            }
        }
    }
    0.0
}
