//! 62-68行帯の後半: 破棄・フラグ木・親追加・表示・構築など。
use crate::{ev, Log};

/// スカラ削除対象（0x00aa51a0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScalarObj {
    pub member_a: Option<u32>,
    pub member_b: Option<u32>,
}
impl ScalarObj {
    /// 0x00aa51a0: 表を差し替えてから破棄処理（2要素を順に削除）を行う。
    pub fn dispose(&mut self, log: &mut Log) {
        ev(log, "set_table");
        if self.member_a.take().is_some() {
            ev(log, "delete_a");
        }
        if self.member_b.take().is_some() {
            ev(log, "delete_b");
        }
    }
}

/// フラグ木（0x00aabca0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlagNode {
    pub flags: u32,
    pub children: Vec<FlagNode>,
}
/// 0x00aabca0: フラグ2と4を立て16を消し、子へ再帰する。
pub fn apply_flags(node: &mut FlagNode) {
    node.flags |= 2;
    node.flags |= 4;
    node.flags &= !0x10;
    for c in node.children.iter_mut() {
        apply_flags(c);
    }
}

/// ファイルの親リスト（0x00aa5950）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileParents {
    pub list: Option<Vec<u32>>,
}
impl FileParents {
    /// 0x00aa5950: リストが無ければ作る。既にあれば検索して在れば早期帰り。
    /// 無ければ挿入し、ファイル側へも所有者追加を呼ぶ。
    pub fn add(
        &mut self,
        file: u32,
        search: &mut dyn FnMut(u32) -> i32,
        log: &mut Log,
    ) -> bool {
        if self.list.is_none() {
            ev(log, "create_list");
            self.list = Some(Vec::new());
        } else if search(file) != -1 {
            return false;
        }
        ev(log, "insert");
        self.list.as_mut().unwrap().push(file);
        ev(log, "reciprocal");
        true
    }
}

/// 0x00aa6170: 基底の表示行のあと、ラベルと9つの真偽値を順に追加。
pub fn viewer_bsx_lines(flags: [bool; 9], label: &str, log: &mut Log) -> Vec<String> {
    ev(log, "base");
    let names = [
        "bAnimated",
        "bHavok",
        "bRagDoll",
        "bComplex",
        "bAddon",
        "bEditorMarker",
        "bDynamic",
        "bArticulated",
        "bIKTarget",
    ];
    let mut lines = vec![label.to_string()];
    for (i, n) in names.iter().enumerate() {
        lines.push(format!("{} {}", n, flags[i]));
    }
    lines
}

/// 0x00aaff20: クラス名ラベルと詳細度2値を順に追加（基底呼び出しは無い）。
pub fn viewer_lod_lines(lod: i32, num: u32, label: &str) -> Vec<String> {
    vec![
        label.to_string(),
        format!("m_iLOD {}", lod),
        format!("m_uiNumLODs {}", num),
    ]
}

/// 構築された要素木（0x00ab2d70）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BuiltNode {
    pub children: [u32; 3],
    pub second_rotation: [[f32; 3]; 3],
    pub third_translation: [f32; 3],
}
/// 0x00ab2d70: 要素を生成し、子を3つ作る。2つ目には大域角の回転行列を、
/// 3つ目には z 平行移動を設定し、3子を順に付着させる。
pub fn build_node(
    x: f32,
    y: f32,
    z: f32,
    a0: i32,
    a1: i32,
    a2: i32,
    angle: f32,
    log: &mut Log,
    make: &mut dyn FnMut(f32, f32, f32, i32, i32, i32) -> u32,
    sincos: &mut dyn FnMut(f32) -> (f32, f32),
) -> BuiltNode {
    ev(log, "make_node");
    let first = make(x, y, z, a0, a1, a2);
    let second = make(x, 0.0, 0.0, a0, 1, a2);
    let (sin, cos) = sincos(angle);
    let rotation = [
        [1.0, 0.0, 0.0],
        [0.0, cos, sin],
        [0.0, -sin, cos],
    ];
    let third = make(x, 0.0, 0.0, a0, 1, a2);
    let translation = [0.0, 0.0, z];
    ev(log, "attach");
    ev(log, "attach");
    ev(log, "attach");
    BuiltNode {
        children: [first, second, third],
        second_rotation: rotation,
        third_translation: translation,
    }
}

/// 0x00aa6f80: 基底初期化のあと2フィールドを0にし表を設定する。
pub fn init_value_node(table_id: u32, log: &mut Log) -> (u32, u32, u32) {
    ev(log, "base");
    (0, 0, table_id)
}

/// 待ち行列（0x00aa4df0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QueueS {
    pub entries: Vec<u32>,
    pub manager_threads: Option<u32>,
}
impl QueueS {
    /// 0x00aa4df0: 記憶文脈（seam）の中で管理者を削除し、全要素のデータを
    /// 解放して要素を削除する。keep_empty でなければ要素と管理者を再生成する。
    pub fn clear(&mut self, keep_empty: bool, log: &mut Log) -> Vec<u32> {
        ev(log, "ctx_enter");
        let threads = self.manager_threads.unwrap_or(0);
        ev(log, "delete_manager");
        self.manager_threads = None;
        let old = std::mem::take(&mut self.entries);
        let mut done = Vec::new();
        for e in old {
            ev(log, "release_data");
            ev(log, "delete_entry");
            done.push(e);
        }
        if !keep_empty {
            self.entries.push(0);
            ev(log, "create_entry");
            self.manager_threads = Some(threads);
            ev(log, "create_manager");
        }
        ev(log, "ctx_exit");
        done
    }
}

/// 0x00aab1c0: 生成して複写初期化 seam を呼ぶ。
pub fn factory_copy_create(new_id: u32, _argument: i32, log: &mut Log) -> u32 {
    ev(log, "create");
    ev(log, "copy_init");
    new_id
}

/// 0x00aae560: 生成して初期化 seam を呼ぶ（別対象）。
pub fn factory_create_c(new_id: u32, _argument: u32, log: &mut Log) -> u32 {
    ev(log, "create");
    ev(log, "init");
    new_id
}
