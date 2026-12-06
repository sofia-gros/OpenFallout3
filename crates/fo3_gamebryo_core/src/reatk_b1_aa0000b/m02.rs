//! 57-61行帯: 範囲解析・生成・登録書き込み・走査など。
use crate::{ev, Log};

/// 0x00aa9930: 名前末尾の数字列を取り出し、区切り文字列で最小/最大を決める。
/// 区切りが無く文字列があれば両方同じ値。変換は seam。
pub fn parse_range(
    name: &str,
    dash: &str,
    atoi: &mut dyn FnMut(&str) -> i32,
) -> (u8, u8) {
    let bytes = name.as_bytes();
    let len = bytes.len();
    let mut i: usize = 1;
    while i <= len {
        let c = bytes[len - i];
        if !(c.is_ascii_digit() || c == b'-') {
            break;
        }
        i += 1;
    }
    let start = if i > len { 0 } else { len + 1 - i };
    let s = &name[start..];
    let mut i_min: i32 = 0;
    let mut i_max: i32 = 0xff;
    if let Some(pos) = s.find(dash) {
        if pos != 0 {
            i_min = atoi(&s[..pos]);
        }
        let rest = &s[pos + dash.len()..];
        if !rest.is_empty() {
            i_max = atoi(rest);
        }
    } else if !s.is_empty() {
        i_min = atoi(s);
        i_max = i_min;
    }
    let low = if i_min < i_max { i_min } else { i_max };
    let high = if i_min > i_max { i_min } else { i_max };
    (low as u8, high as u8)
}

/// 0x00aaa710: 生成して初期化 seam を呼ぶ。
pub fn factory_create_a(new_id: u32, _argument: u32, log: &mut Log) -> u32 {
    ev(log, "create");
    ev(log, "init");
    new_id
}

/// 番号つき表（0x00aae9e0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IndexTable {
    pub slots: Vec<i32>,
    pub applied: Vec<u32>,
}
impl IndexTable {
    /// 0x00aae9e0: 型一致かつ番号が有効な時だけ。埋まっていれば何もせず、
    /// 範囲外なら容量を 10 単位で広げてから適用し値を書く。
    pub fn insert(
        &mut self,
        item: Option<(bool, u32)>,
        argument: u32,
        log: &mut Log,
        value_of: &mut dyn FnMut(u32) -> i32,
    ) {
        if let Some((matches, index)) = item {
            if !matches || index == u32::MAX {
                return;
            }
            let idx = index as usize;
            if idx < self.slots.len() {
                if self.slots[idx] != -1 {
                    return;
                }
            } else {
                let cap = self.slots.len() as u32;
                let new_cap = cap + 10 * ((index - cap + 1) / 10 + 1);
                self.slots.resize(new_cap as usize, -1);
                ev(log, "grow");
            }
            ev(log, "apply");
            self.applied.push(argument);
            self.slots[idx] = value_of(argument);
        }
    }
}

/// 登録コレクション（0x00ab5940）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RegColl {
    pub key_present: bool,
}
/// 書き込む設定（0x00ab5940）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Setting {
    pub name: Option<String>,
    pub value: i32,
}
/// 0x00ab5940: 名前が無ければ偽。キーが無ければ開いて閉じる。
/// 種別1なら名前の先頭文字を 's' に替えて書く。
pub fn write_setting(
    coll: &mut RegColl,
    setting: &Setting,
    log: &mut Log,
    size_of: &mut dyn FnMut() -> u32,
    type_of: &mut dyn FnMut(&str) -> u32,
    write: &mut dyn FnMut(&str, i32, u32, u32) -> bool,
) -> bool {
    let mut result = false;
    if let Some(name) = &setting.name {
        let opened = !coll.key_present;
        if opened {
            ev(log, "open");
            coll.key_present = true;
        }
        if coll.key_present {
            let size = size_of();
            let ty = type_of(name);
            let mut effective = name.clone();
            if ty == 1 {
                effective.replace_range(..1, "s");
            }
            result = write(&effective, setting.value, ty, size);
        }
        if opened {
            ev(log, "close");
            coll.key_present = false;
        }
    }
    result
}

/// 位置つき複製対象（0x00aa15d0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClonePos {
    pub pos: [f32; 3],
    pub other: [f32; 3],
}
impl ClonePos {
    /// 0x00aa15d0: 生成→基底コピー→位置設定 seam→もう一方の位置を写す。
    pub fn clone_it(&self, new_id: u32, log: &mut Log) -> (u32, ClonePos) {
        ev(log, "create");
        ev(log, "base_copy");
        ev(log, "set_pos");
        (new_id, ClonePos { pos: self.pos, other: self.other })
    }
}

/// 0x00aaa2c0: 生成だけを行う。
pub fn plain_create_a(new_id: u32, log: &mut Log) -> u32 {
    ev(log, "create");
    new_id
}

/// 0x00ab5ce0: 名前取得→変換→解析→生成の順。
pub fn create_from_name(
    new_id: u32,
    get_name: &mut dyn FnMut() -> String,
    log: &mut Log,
) -> u32 {
    let _name = get_name();
    ev(log, "convert");
    ev(log, "parse");
    ev(log, "create");
    new_id
}

/// 子を持つ要素（0x00ab8dc0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdNode {
    pub children: Vec<u32>,
}
/// 0x00ab8dc0: 部分を消去し、要素があればゼロデータで更新してから
/// 子を末尾から先頭へ逆順に処理する。
pub fn update_children(root: Option<&UpdNode>, log: &mut Log, order: &mut Vec<u32>) {
    ev(log, "clear_sub");
    if let Some(node) = root {
        ev(log, "update_node");
        let mut i = node.children.len();
        while i != 0 {
            i -= 1;
            order.push(node.children[i]);
        }
    }
}

/// 地図の要素（0x00abb340）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MapNodeS {
    pub value_refs: Option<i32>,
    pub has_key: bool,
}
/// 0x00abb340: 各要素で参照を減らし（0で削除）、鍵を消して空きリストへ戻す。
pub fn clear_map(nodes: &mut [MapNodeS], log: &mut Log) {
    for n in nodes.iter_mut() {
        if let Some(refs) = n.value_refs {
            ev(log, "dec_ref");
            if refs - 1 == 0 {
                ev(log, "delete_value");
            }
            n.value_refs = None;
        }
        ev(log, "lock");
        n.has_key = false;
        ev(log, "free_node");
        ev(log, "release");
    }
}

/// 0x00aaaf70: 生成だけを行う（別対象）。
pub fn plain_create_b(new_id: u32, log: &mut Log) -> u32 {
    ev(log, "create");
    new_id
}

/// フィールド複写元（0x00aa9a10）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CopySrc {
    pub first: u8,
    pub second: u8,
    pub mode: u8,
}
/// フィールド複写先（0x00aa9a10）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CopyDst {
    pub first: u8,
    pub second: u8,
    pub mode: u8,
}
impl CopySrc {
    /// 0x00aa9a10: 基底コピー→2バイトを写す→モード設定 seam。
    pub fn copy_into(&self, dst: &mut CopyDst, log: &mut Log) {
        ev(log, "base_copy");
        dst.first = self.first;
        dst.second = self.second;
        ev(log, "set_mode");
        dst.mode = self.mode;
    }
}

/// 0x00aa9c80: 基底の表示行のあと Min/Max/Current/Enabled を順に追加。
pub fn viewer_range_lines(
    enabled: bool,
    current: u8,
    minimum: u8,
    maximum: u8,
    log: &mut Log,
) -> Vec<String> {
    ev(log, "base");
    vec![
        format!("Min {}", minimum),
        format!("Max {}", maximum),
        format!("Current {}", current),
        format!("Enabled {}", enabled),
    ]
}

/// 0x00aaa290: 引数へ接触 seam を呼んでから、末尾フィールド同士を比べる。
pub fn touch_and_compare(self_ac: u32, other_ac: u32, _argument: u32, log: &mut Log) -> bool {
    ev(log, "touch");
    self_ac == other_ac
}

/// 0x00aabe60: 値つきで生成する。
pub fn create_with_value(new_id: u32, _value: u32, log: &mut Log) -> u32 {
    ev(log, "create_value");
    new_id
}

/// ワーカーのプール（0x00aa25b0）。各ワーカーは [起こす側の件数, 錠側の件数]。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PoolLock {
    pub count_pending: i32,
    pub count_refs: i32,
    pub workers: Vec<[i32; 2]>,
}
impl PoolLock {
    /// 0x00aa25b0: 大域フラグを消し参照を増やし、1になった時だけ
    /// 保留が空くまで待ち、全ワーカーを起こしてから錠を掛け保留を増やす。
    pub fn lock_first(
        &mut self,
        global_flag: &mut bool,
        log: &mut Log,
        sleep: &mut dyn FnMut(),
    ) -> bool {
        *global_flag = false;
        self.count_refs += 1;
        if self.count_refs == 1 {
            while self.count_pending != 0 {
                sleep();
                ev(log, "sleep");
            }
            for w in self.workers.iter_mut() {
                if w[0] == 0 {
                    ev(log, "wake_unlock");
                    w[0] += 1;
                }
                ev(log, "lock_worker");
                w[1] -= 1;
                self.count_pending += 1;
            }
            return true;
        }
        false
    }
}

/// 初期化後の要素（0x00aa9840）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NodeInit {
    pub flag_ae: u8,
    pub flag_ad: u8,
    pub table: u32,
    pub flag_af: u8,
    pub flag_ac: u8,
}
/// 0x00aa9840: 基底初期化のあと、フラグと表を決まった順で設定する。
pub fn init_node(table_id: u32, log: &mut Log) -> NodeInit {
    ev(log, "base");
    NodeInit { flag_ae: 0, flag_ad: 0, table: table_id, flag_af: 0xff, flag_ac: 1 }
}

/// 0x00ab9fa0: 入口の判定が真の時だけ、全要素へ引数を順に適用する。
pub fn broadcast_apply(gate: bool, items: &[u32], log: &mut Log) -> bool {
    if !gate {
        return false;
    }
    for _ in items {
        ev(log, "apply_item");
    }
    true
}
