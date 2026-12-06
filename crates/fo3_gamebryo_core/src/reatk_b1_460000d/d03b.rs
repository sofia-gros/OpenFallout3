//! d03b: 0x00471830 の下書き。
//! 未同定の呼び出し先・全域値は named seam として差し込む。

// ---------- 0x00471830: ノード接続処理 ----------

/// 全域キー（文字列グローバル）のトークン。
pub const EXTRA_KEY: usize = 0x0106_e808;
/// 空文字列グローバルのトークン。
pub const EMPTY_STR: usize = 0x00e2_07a8;
/// 書式トークン: 親が見つからない。
pub const FMT_PARENT_MISSING: usize = 0x00db_fe30;
/// 書式トークン: 付帯情報なし。
pub const FMT_NO_EXTRA: usize = 0x00db_fdf0;
/// 書式トークン: 取得元なし。
pub const FMT_NO_SOURCE: usize = 0x00db_fdb8;
/// 書式トークン: 連鎖不整合。
pub const FMT_CHAIN: usize = 0x00db_fd74;
/// 書式トークン: 種別不一致。
pub const FMT_KIND: usize = 0x00db_fd30;
/// 書式トークン: 対象なし。
pub const FMT_NO_T: usize = 0x00db_fcf8;
/// 子名前トークン（スケール対象）。
pub const NAME_SCB: usize = 0x00db_fdb4;
/// 子名前トークン（分岐対象）。
pub const NAME_BP: usize = 0x00db_fb64;
/// 子名前トークン（上位引き）。
pub const NAME_UPB: usize = 0x00db_fdb0;

/// 付帯情報。
#[derive(Clone, Debug)]
pub struct ExtraInfo {
    /// 名前。
    pub name: String,
}

/// X 情報の内側。
#[derive(Clone, Copy, Debug)]
pub struct XInner {
    /// フィールド 0x04。
    pub field04: i32,
}

/// X 情報。
#[derive(Clone, Copy, Debug)]
pub struct XInfo {
    /// フィールド 0x1C。
    pub field1c: Option<XInner>,
}

/// 連鎖の第3段。
#[derive(Clone, Copy, Debug)]
pub struct Q10 {
    /// フィールド 0x08。
    pub field08: Option<usize>,
}

/// 連鎖の第2段。
#[derive(Clone, Copy, Debug)]
pub struct Q8 {
    /// フィールド 0x10。
    pub field10: Option<Q10>,
}

/// 連鎖の第1段。
#[derive(Clone, Copy, Debug)]
pub struct QInfo {
    /// オブジェクトトークン。
    pub id: usize,
    /// フィールド 0x08。
    pub field08: Option<Q8>,
}

/// T 情報。
#[derive(Clone, Copy, Debug)]
pub struct TInfo {
    /// フィールド 0x10。
    pub field10: Option<QInfo>,
}

/// 0x00471830 が使う外部呼び出しの seam 群。
pub trait AttachSeams {
    /// キーで付帯情報の取得元を引く。
    fn lookup_extra_source(&mut self, node: usize, key: usize) -> Option<usize>;
    /// 取得元から付帯情報を得る。
    fn extra_from(&mut self, src: usize) -> Option<ExtraInfo>;
    /// ルート直下を名前で探す。
    fn find_root_child(&mut self, root: usize, name: &str, flag: i32) -> Option<usize>;
    /// 子を名前トークンで探す。
    fn find_child(&mut self, node: usize, token: usize, flag: i32) -> Option<usize>;
    /// X 情報を得る。
    fn get_x(&mut self, root: usize) -> Option<XInfo>;
    /// 接続通知。
    fn notify_attach(&mut self, obj: usize);
    /// 書式付きログ出力。
    fn log_error(&mut self, fmt_token: usize, args: &[String]);
    /// ノード名。
    fn node_name(&mut self, node: usize) -> String;
    /// ノードのスケール（フィールド 0x64）。
    fn node_scale(&mut self, node: usize) -> f32;
    /// ノードのスケール設定。
    fn node_set_scale(&mut self, node: usize, v: f32);
    /// ノードのフラグ OR（フィールド 0x30）。
    fn node_or_flags(&mut self, node: usize, bits: u32);
    /// 子の接続（仮想関数）。
    fn attach_child(&mut self, parent: usize, child: usize, flag: i32);
    /// ノード更新（仮想関数）。
    fn node_update(&mut self, node: usize, time: f32, flags: [bool; 5], arg: i32);
    /// 全域ティック値。
    fn global_tick(&mut self) -> u32;
    /// シングルトンへの登録。
    fn singleton_register(&mut self, obj: usize);
    /// ノードの再計算。
    fn refresh_node(&mut self, node: usize, a: i32);
    /// ノードのワールド更新。
    fn node_update_world(&mut self, node: usize);
    /// サブ初期化 A。
    fn sub_init_a(&mut self, obj: usize);
    /// サブ初期化 B。
    fn sub_init_b(&mut self, obj: usize);
    /// 現在ルートの取得。
    fn current_root(&mut self, a: i32) -> usize;
    /// 文字列インターン。
    fn intern(&mut self, token: usize) -> usize;
    /// インターンの解放（空文字列グローバル以外）。
    fn intern_release(&mut self, ptr: usize);
    /// 特殊ノードの取得。
    fn special_node(&mut self, a: i32) -> usize;
    /// 2引数の仕上げ呼び出し。
    fn finish_two(&mut self, obj: usize, a: i32, b: i32);
    /// 4引数の仕上げ呼び出し。
    fn finish_four(&mut self, obj: usize, a: i32, b: i32, c: i32, d: i32);
    /// T 情報を得る。
    fn get_t(&mut self, obj: usize) -> Option<TInfo>;
    /// 連鎖先のフラグ取得（マスク前）。
    fn q_flags(&mut self, q: usize) -> i32;
}

/// 0x00471830: 付帯情報から親を探して対象を接続し、分岐ノードの再配置と
/// 種別チェックを行い、最後に仕上げ呼び出しをする。
/// 特殊ノード一致時は仕上げ（2引数）を呼んで早期に戻る。
pub fn attach_node(
    root: usize,
    obj: usize,
    flag_node: Option<usize>,
    a3: Option<usize>,
    a4: i32,
    seams: &mut dyn AttachSeams,
) {
    let mut parent: Option<usize> = None;
    let mut source: Option<usize> = None;
    if let Some(flag) = flag_node {
        source = seams.lookup_extra_source(flag, EXTRA_KEY);
    }
    if source.is_none() {
        source = seams.lookup_extra_source(obj, EXTRA_KEY);
    }
    if let Some(src) = source {
        if let Some(extra) = seams.extra_from(src) {
            parent = seams.find_root_child(root, &extra.name, 1);
            if parent.is_none() {
                let special = match seams.get_x(root) {
                    Some(x) => matches!(x.field1c, Some(inner) if inner.field04 == 0x2b),
                    None => false,
                };
                if special {
                    seams.notify_attach(obj);
                } else {
                    let obj_name = seams.node_name(obj);
                    seams.log_error(FMT_PARENT_MISSING, &[extra.name.clone(), obj_name]);
                }
            }
        } else {
            let obj_name = seams.node_name(obj);
            seams.log_error(FMT_NO_EXTRA, &[obj_name]);
        }
    } else {
        let obj_name = seams.node_name(obj);
        seams.log_error(FMT_NO_SOURCE, &[obj_name]);
    }

    let mut scale: f32 = 1.0;
    if let Some(parent_node) = parent {
        scale = seams.node_scale(parent_node);
        seams.attach_child(parent_node, obj, 1);
        let time = seams.global_tick() as f32;
        seams.node_update(obj, time, [false; 5], 0);
        seams.singleton_register(obj);
        if let Some(scb) = seams.find_child(obj, NAME_SCB, 1) {
            seams.attach_child(parent_node, scb, 1);
            seams.refresh_node(parent_node, 1);
            seams.node_update_world(scb);
            seams.sub_init_a(obj);
            seams.sub_init_b(obj);
        }
    }

    if let Some(bp) = seams.find_child(obj, NAME_BP, 1) {
        if root == seams.current_root(1) {
            seams.node_or_flags(bp, 1);
        } else {
            seams.node_set_scale(bp, scale.abs());
            let key = seams.intern(NAME_UPB);
            let e = seams.lookup_extra_source(bp, key);
            if key != EMPTY_STR {
                seams.intern_release(key);
            }
            if let Some(e) = e {
                if let Some(extra) = seams.extra_from(e) {
                    if let Some(q) = seams.find_root_child(root, &extra.name, 1) {
                        seams.attach_child(q, bp, 1);
                    }
                }
            }
        }
    }

    if let Some(a3) = a3 {
        if a3 == seams.special_node(1) {
            seams.finish_two(obj, 1, 1);
            return;
        }
    }
    if a4 == 5 {
        if let Some(t) = seams.get_t(obj) {
            let q = t.field10;
            let broken = match &q {
                None => true,
                Some(q) => match &q.field08 {
                    None => true,
                    Some(q8) => match &q8.field10 {
                        None => true,
                        Some(q10) => q10.field08.is_none(),
                    },
                },
            };
            if broken {
                let obj_name = seams.node_name(obj);
                seams.log_error(FMT_CHAIN, &[obj_name]);
            }
            if let Some(q) = q {
                if (seams.q_flags(q.id) & 0x7f) != 5 {
                    let obj_name = seams.node_name(obj);
                    seams.log_error(FMT_KIND, &[obj_name]);
                }
            }
        } else {
            let obj_name = seams.node_name(obj);
            seams.log_error(FMT_NO_T, &[obj_name]);
        }
    }
    seams.finish_four(obj, 6, 1, 1, 1);
}
