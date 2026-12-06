//! m03: リスト複写（重複除去／エントリ複写）・監視子登録・記録書き出し・
//! ストリーム読み・変換ホルダ生成の下書き群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000/m03.rs

use crate::reatk_b1_420000::chain::{chain_add_head, chain_prepend, Chain};
use crate::reatk_b1_420000::m01b::ValueEntry;

#[cfg(test)]
#[path = "m03_tests.rs"]
mod tests;

// ================= 0x00421e00 / 0x00421ef0 =================

/// 重複を除くリスト複写の共通トレース。
///
/// 型変換（シーム）できなければ何もしない。自分のリストを消去（シーム）
/// してから相手リストを走査（末尾空ノードで打ち切り）し、自分のリストに
/// 無く null でない値だけを Prepend する（結果は逆順）。
fn copy_unique_list_core(
    head: &mut Chain,
    source: Option<&Chain>,
    clear_list: &mut dyn FnMut(&mut Chain),
) {
    let source = match source {
        Some(s) => s,
        None => return,
    };
    clear_list(head);
    let mut idx = 0usize;
    loop {
        if idx >= source.items.len() {
            break;
        }
        if source.is_terminal_empty(idx) {
            break;
        }
        let value = source.items[idx];
        idx += 1;
        if !head.items.contains(&value) && value != 0 {
            chain_prepend(head, value);
        }
    }
}

/// 重複を除くリスト複写（0x00421e00、型トークン A）。
pub fn copy_list_unique_a(head: &mut Chain, source: Option<&Chain>, clear_list: &mut dyn FnMut(&mut Chain)) {
    copy_unique_list_core(head, source, clear_list);
}

/// 重複を除くリスト複写（0x00421ef0、型トークン B）。トレースは 0x00421e00 と同一。
pub fn copy_list_unique_b(head: &mut Chain, source: Option<&Chain>, clear_list: &mut dyn FnMut(&mut Chain)) {
    copy_unique_list_core(head, source, clear_list);
}

// ================= 0x00422420 / 0x004224d0 =================

/// エントリ複写リストの共通トレース。
///
/// 型変換（シーム）できれば、自分のリストを消去（メンバー関数シーム）し、
/// 相手リストを do-while で走査（末尾空ノードで打ち切り）して各エントリを
/// バイト複写し Add（head-swap 挿入、null ガード付き）で自分のリストへ積む。
fn copy_entries_core(
    head: &mut Chain,
    entries: &mut Vec<ValueEntry>,
    source: Option<&Chain>,
    clear_list: &mut dyn FnMut(&mut Chain),
) {
    let source = match source {
        Some(s) => s,
        None => return,
    };
    clear_list(head);
    let mut idx = 0usize;
    loop {
        if idx >= source.items.len() {
            break;
        }
        if source.is_terminal_empty(idx) {
            break;
        }
        let value_id = source.items[idx];
        idx += 1;
        let copy = entries[(value_id - 1) as usize];
        entries.push(copy);
        let copy_id = entries.len() as u32;
        chain_add_head(head, copy_id);
        if idx >= source.items.len() {
            break;
        }
    }
}

/// エントリ複写（0x00422420、型トークン A）。
pub fn copy_entries_a(
    head: &mut Chain,
    entries: &mut Vec<ValueEntry>,
    source: Option<&Chain>,
    clear_list: &mut dyn FnMut(&mut Chain),
) {
    copy_entries_core(head, entries, source, clear_list);
}

/// エントリ複写（0x004224d0、型トークン B）。トレースは 0x00422420 と同一。
pub fn copy_entries_b(
    head: &mut Chain,
    entries: &mut Vec<ValueEntry>,
    source: Option<&Chain>,
    clear_list: &mut dyn FnMut(&mut Chain),
) {
    copy_entries_core(head, entries, source, clear_list);
}

// ================= 0x004221d0 =================

/// 監視子の配列（データバッファ id、容量、要素数）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChildArray {
    /// バッファ id（None = なし）。
    pub data: Option<u32>,
    /// 容量。
    pub capacity: u32,
    /// 要素数。
    pub size: u32,
}

/// 監視子。
#[derive(Clone, Debug, Default)]
pub struct WatchChild {
    /// 種別。
    pub kind: i32,
    /// フラグ（引数 flag の複写）。
    pub flag01: bool,
    /// 完了したか。
    pub done: bool,
    /// 配列。
    pub array: ChildArray,
}

/// 監視所有者（マスクと子 id の並び）。
#[derive(Clone, Debug, Default)]
pub struct WatchOwner {
    /// 種別マスク。
    pub mask: u32,
    /// 子 id の並び（data 配列）。
    pub children: Vec<u32>,
}

/// 監視子の登録（0x004221d0）。
///
/// トレース: マスクに種別のビットがあれば即戻る。ビットを立て、子を
/// 作ってリストの新規添字へ入れ、種別・フラグ・未完了を設定する。
/// フラグが真なら完了にして即戻る。対象がアクタ種別でない／プレイヤー
/// 本人／生存していない、のいずれかなら戻る（シームで判定）。監視者へ
/// 登録（シーム、参照ハンドル付き）を呼んで子の配列を埋め、先行する
/// 子を新しい順に辿り、最初の未完了の子についてだけ配列比較（シーム）
/// を行い、一致したら自分を完了にし、自分の配列バッファがあれば解放
/// （シーム）してバッファ・容量・要素数を 0 に戻す。その子が未完了
/// なら一致しなくてもそこで戻る。
#[allow(clippy::too_many_arguments)]
pub fn register_watch_child(
    owner: &mut WatchOwner,
    arena: &mut Vec<WatchChild>,
    actor: u32,
    kind: i32,
    flag: bool,
    player_id: u32,
    is_actor_type: &mut dyn FnMut(u32) -> bool,
    is_alive: &mut dyn FnMut(u32) -> bool,
    get_ref_handle: &mut dyn FnMut(u32) -> u32,
    watcher_register: &mut dyn FnMut(u32, u32, &mut ChildArray),
    arrays_equal: &mut dyn FnMut(&ChildArray, &ChildArray) -> bool,
    free_buffer: &mut dyn FnMut(u32),
) {
    if owner.mask & (1u32 << kind) != 0 {
        return;
    }
    owner.mask |= 1u32 << kind;
    arena.push(WatchChild::default());
    let child_id = arena.len() as u32;
    let index = owner.children.len();
    owner.children.push(child_id);
    {
        let child = &mut arena[(child_id - 1) as usize];
        child.kind = kind;
        child.flag01 = flag;
        child.done = false;
    }
    if flag {
        arena[(child_id - 1) as usize].done = true;
        return;
    }
    if !is_actor_type(actor) {
        return;
    }
    if actor == player_id {
        return;
    }
    if !is_alive(actor) {
        return;
    }
    let handle = get_ref_handle(actor);
    let mut array = arena[(child_id - 1) as usize].array;
    watcher_register(actor, handle, &mut array);
    arena[(child_id - 1) as usize].array = array;
    if index > 0 {
        let mut i = index as i32 - 1;
        while i >= 0 {
            let other_id = owner.children[i as usize];
            let other_done = arena[(other_id - 1) as usize].done;
            if !other_done {
                let other_array = arena[(other_id - 1) as usize].array;
                let mine = arena[(child_id - 1) as usize].array;
                if arrays_equal(&other_array, &mine) {
                    let child = &mut arena[(child_id - 1) as usize];
                    child.done = true;
                    if let Some(data) = child.array.data {
                        free_buffer(data);
                        child.array.data = None;
                        child.array.capacity = 0;
                        child.array.size = 0;
                    }
                }
                return;
            }
            i -= 1;
        }
    }
}

// ================= 0x00422890 =================

/// フィールド記録（+0x0C の値、名前、+0x0E の値）。
#[derive(Clone, Debug, Default)]
pub struct FieldRecord {
    /// +0x0C の値。
    pub field_0c: u16,
    /// 名前文字列。
    pub name: String,
    /// +0x0E の値。
    pub field_0e: u16,
}

/// 記録フィールドの書き出し（0x00422890）。
///
/// トレース: 'MANF' に +0x0C、'LLUF' に名前（長さは終端文字を含む
/// Length()+1）、'MANT' に +0x0E の順で書き出す（書き出し先はシーム）。
pub fn write_record_fields(
    rec: &FieldRecord,
    write_u16: &mut dyn FnMut(u32, u16),
    write_str: &mut dyn FnMut(u32, &str, usize),
) {
    write_u16(0x4D41_4E46, rec.field_0c);
    write_str(0x4C4C_5546, &rec.name, rec.name.len() + 1);
    write_u16(0x4D41_4E54, rec.field_0e);
}

// ================= 0x00422a30 =================

/// 3 ワードの所有者。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Words3 {
    /// 3 ワード（各 4 バイト）。
    pub words: [u32; 3],
}

/// ストリームの見え方（シーム）: 種別値、バイト交換フラグ、読み取り済み 12 バイト。
#[derive(Clone, Copy, Debug)]
pub struct StreamView {
    /// 種別チェックの戻り値。
    pub fourcc: u32,
    /// バイト交換が必要か。
    pub swap_bytes: bool,
    /// 読み取りで得られる 12 バイト。
    pub bytes: [u8; 12],
}

/// ストリームから 3 ワードを読む（0x00422a30）。
///
/// トレース: ストリームがあり種別が 0x4F424D58 なら 12 バイトを読み
/// （シームの bytes）、交換フラグが false（成功フラグの初期値）と比較して
/// 異なれば 3 ワード全てをバイト交換し、成功を返す。それ以外は false。
pub fn load_words_from_stream(owner: &mut Words3, stream: Option<&StreamView>) -> bool {
    let mut success = false;
    if let Some(stream) = stream {
        if stream.fourcc == 0x4F42_4D58 {
            for i in 0..3 {
                let chunk: [u8; 4] = stream.bytes[i * 4..i * 4 + 4].try_into().unwrap();
                owner.words[i] = u32::from_ne_bytes(chunk);
            }
            if stream.swap_bytes != success {
                for w in owner.words.iter_mut() {
                    *w = w.swap_bytes();
                }
            }
            success = true;
        }
    }
    success
}

// ================= 0x00422ba0 =================

/// 変換元（シームで得た値の組）。
#[derive(Clone, Copy, Debug)]
pub struct TransformSource {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
    /// 位置取得シームの結果。
    pub pos: [f32; 3],
    /// 回転取得シームの結果。
    pub rot: [f32; 3],
    /// 値取得シームの結果。
    pub value: i32,
}

/// 変換ノードの種別。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TransformNode {
    /// 位置のみ（原点近傍用）。
    PositionOnly {
        /// 位置。
        pos: [f32; 3],
        /// 設定された値。
        value: i32,
    },
    /// 回転＋位置。
    Rotated {
        /// 回転。
        rot: [f32; 3],
        /// 位置。
        pos: [f32; 3],
        /// 設定された値。
        value: i32,
    },
}

/// 変換ホルダ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformHolder {
    /// 保持するノード。
    pub node: TransformNode,
}

/// 変換ホルダの生成（0x00422ba0）。
///
/// トレース: 入力が無ければ空を返す。全成分の絶対値が 0.01 未満なら
/// 位置のみのノード（位置シームのみ）、そうでなければ回転＋位置の
/// ノード（回転シーム→位置シームの順）を作る。どちらの場合も値設定
/// （シームの value）を適用してからホルダへ入れる。
pub fn make_transform_holder(src: Option<&TransformSource>) -> Option<TransformHolder> {
    let src = src?;
    let eps = 0.01f32;
    let node = if src.x.abs() < eps && src.y.abs() < eps && src.z.abs() < eps {
        TransformNode::PositionOnly { pos: src.pos, value: src.value }
    } else {
        TransformNode::Rotated { rot: src.rot, pos: src.pos, value: src.value }
    };
    Some(TransformHolder { node })
}
