//! メッシュ粒子システムまわりの下書き。
//!
//! 更新分岐、選択更新、色取得のオフセット計算を台帳トレースどおりに実装する。

/// 粒子システムの状態。
#[derive(Clone, Debug)]
pub struct MeshParticleSystem {
    /// 事前システムフラグ。
    pub pre_systems: bool,
    /// 最終時刻。
    pub last_time: f32,
    /// 更新中かどうか。
    pub updating: bool,
    /// 更新が必要かどうか。
    pub needs_update: bool,
    /// 遅延フラグ（114 番地相当）。
    pub flag114: bool,
}
impl Default for MeshParticleSystem {
    fn default() -> Self {
        Self::new_system()
    }
}
impl MeshParticleSystem {
    /// 構築する。事前システムフラグを立て、最終時刻を番兵値にする。
    pub fn new_system() -> Self {
        Self {
            pre_systems: true,
            last_time: f32::NEG_INFINITY,
            updating: false,
            needs_update: false,
            flag114: false,
        }
    }
    /// 確保して構築する版。最終時刻 0、フラグを立てる。
    pub fn allocated() -> Self {
        Self {
            pre_systems: true,
            last_time: 0.0,
            updating: false,
            needs_update: false,
            flag114: true,
        }
    }
    /// 複製する。構築し直してから最終時刻とフラグを写す。
    pub fn clone_system(&self) -> Self {
        let mut s = Self::new_system();
        s.last_time = self.last_time;
        s.flag114 = self.flag114;
        s
    }
    /// 破棄する。ノードを全て外し基本破棄シームを呼び、
    /// フラグの最下位ビットが立っていれば解放する。解放したかどうかを返す。
    pub fn destroy(&mut self, flags: u32, node_count: &mut usize) -> bool {
        *node_count = 0;
        self.updating = false;
        flags & 1 != 0
    }
}

/// 更新データ。
#[derive(Clone, Debug, Default)]
pub struct UpdateData {
    /// 描画するかどうか。
    pub render: bool,
    /// 補間するかどうか。
    pub interpolate: bool,
    /// 時刻。
    pub time: f32,
    /// 追加フラグ。
    pub extra_flag: bool,
}

/// 更新する。描画時は補間を立てて戻り、それ以外は粒子更新シームを
/// 呼んで最終時刻を記録する。シーム回数を返す。
pub fn update_particle(s: &mut MeshParticleSystem, d: &mut UpdateData) -> usize {
    if d.render {
        d.interpolate = true;
        return 0;
    }
    s.last_time = d.time;
    1
}

/// 遅延更新版（部分着地: 描画分岐と時刻記録を実装し、ノード走査の
/// 遅延対象判定は名前付きシーム `deferred_present` で受ける）。
pub fn update_particle_deferred(
    s: &mut MeshParticleSystem,
    d: &mut UpdateData,
    deferred_present: bool,
) -> (usize, usize) {
    if d.render {
        d.interpolate = true;
        return (0, 0);
    }
    let mut calls = 0usize;
    if d.extra_flag {
        calls += 1; // ノード走査シーム
        calls += 1; // 本体更新シーム
        if deferred_present {
            calls += 1; // 遅延対象の更新シーム
        } else {
            calls += 1; // 後処理シーム
        }
    }
    s.last_time = d.time;
    s.flag114 = d.extra_flag;
    (calls, calls)
}

/// 未対応の警告判定。大文字小文字を区別せず 2 つの雨ファイルと比べ、
/// 一致すれば警告しない。警告する場合はメッセージを作る。
pub fn unsupported_warning(file_path: Option<&str>, object_name: &str, callback_present: bool) -> Option<String> {
    let pname = file_path?;
    let mut warn = true;
    if pname.eq_ignore_ascii_case("Meshes\\Sky\\RainHeavy.NIF") {
        warn = false;
    } else if pname.eq_ignore_ascii_case("Meshes\\Sky\\RainLight.NIF") {
        warn = false;
    }
    if warn {
        let dude = if object_name.is_empty() { "Please" } else { object_name };
        let msg = format!("File {pname} contains a mesh particle system! {dude} remove it.");
        if callback_present {
            return Some(msg);
        }
        return Some(msg);
    }
    None
}

/// 全オブジェクトへ適用する。グループ列と各グループのオブジェクト列を
/// 順にたどり、非空のものへ適用する。適用件数を返す。
pub fn apply_to_all(groups: &[Option<Vec<Option<i32>>>]) -> usize {
    let mut count = 0usize;
    for g in groups.iter().flatten() {
        for o in g.iter().flatten() {
            let _ = o;
            count += 1;
        }
    }
    count
}

/// プロパティを下方へ伝える。基本処理とメッシュノード処理を 1 回ずつ呼ぶ。
pub fn update_properties_downward() -> (usize, usize) {
    (1, 1)
}

/// 中間ノード経由で末端処理を呼ぶ（呼出回数を返す）。
pub fn tail_via_mid() -> usize {
    1
}

/// 選択更新。選択フラグ設定シームを呼び、メッシュノードへ同じ引数で
/// 伝え、剛体フラグを落としてメッシュのフラグから 0x10 を落とす。
pub fn update_selective(
    selective: bool,
    transforms: bool,
    rigid: &mut bool,
    mesh_flags: &mut u32,
) -> (bool, bool, bool) {
    let _ = transforms;
    let args = (selective, true, *rigid);
    *rigid = false;
    *mesh_flags &= !0x10;
    args
}

/// ノードからのコピー。基本コピー後、所有者経由で対象へ値を写し、
/// 浮動小数の絶対値を取り、末端シームを呼ぶ。
#[derive(Clone, Debug, Default)]
pub struct CopyNode {
    /// 値 68。
    pub v68: u32,
    /// 値列 8c..94。
    pub v8c: [u32; 3],
    /// 値 98。
    pub v98: f32,
    /// 対象側の受け値 34。
    pub target34: u32,
    /// 対象側の受け値列 58..。
    pub target58: [u32; 3],
    /// 対象側の受け値 64。
    pub target64: f32,
    /// 末端シーム回数。
    pub tail_calls: usize,
}

/// ノードから対象へコピーする。
pub fn copy_from_node(src: &CopyNode, dst: &mut CopyNode) {
    dst.target34 = src.v68;
    dst.target58 = src.v8c;
    dst.target64 = src.v98.abs();
    dst.tail_calls += 1;
}

/// 送信元から出力へコピーする。送信元が無ければ既定送信元を使う。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SourceBlock {
    /// 値 00。
    pub v00: u32,
    /// 値 04。
    pub v04: u32,
    /// 値 08。
    pub v08: u32,
    /// 値 0c。
    pub v0c: f32,
}

/// 送信元ブロックを出力へ写す（順序は 00, 04, 0c, 08 の読み取り順を保ちつつ代入する）。
pub fn copy_source_to_output(source: Option<&SourceBlock>, default_source: &SourceBlock, out: &mut SourceBlock) {
    let src = source.unwrap_or(default_source);
    let a = src.v00;
    let f = src.v0c;
    out.v00 = a;
    out.v04 = src.v04;
    let data = src.v08;
    out.v0c = f;
    out.v08 = data;
}

/// オブジェクト種別（型階層走査の代用）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectKind {
    /// メッシュ種別。
    Mesh,
    /// グループ種別。
    Group,
    /// その他。
    Other,
}

/// 連結オブジェクトへの適用（部分着地: 連結子の更新と全適用、
/// ノード列の種別別子更新の中核を実装する）。
pub fn apply_linked_objects(
    linked_child: Option<&[Option<usize>]>,
    node_kinds: &[(ObjectKind, Vec<Option<usize>>)],
) -> usize {
    let mut updates = 0usize;
    if let Some(children) = linked_child {
        updates += children.iter().flatten().count();
        updates += 1; // 全適用シーム
    }
    for (kind, children) in node_kinds {
        match kind {
            ObjectKind::Mesh | ObjectKind::Group => {
                for c in children.iter().flatten() {
                    let _ = c;
                    updates += 1;
                    break;
                }
            }
            ObjectKind::Other => {}
        }
    }
    updates
}

/// 粒子色の取得先。テーブルが有効なら (ブロック内ポインタ添字, バイトオフセット)、
/// 無効なら既定色を示す None。
pub fn particle_color_offset(
    has_data: i32,
    block_index: u16,
    color_index: u16,
) -> Option<(usize, usize)> {
    if has_data != 0 {
        let v1 = (block_index as usize) << 5;
        let v2 = color_index as usize * 0x84;
        // テーブル基底から v1 バイトの位置にあるポインタをたどり、v2 + 0x6c を足す。
        return Some((v1, v2 + 0x6c));
    }
    None
}

/// 終了処理を呼ぶだけの関数（戻らない）。シームを呼んだあと中断する。
pub fn fatal_init<F: FnOnce()>(f: F) {
    f();
    std::process::abort();
}
