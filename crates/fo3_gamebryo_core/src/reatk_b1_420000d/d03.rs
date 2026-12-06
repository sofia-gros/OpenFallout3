//! d03: モデル読み込みとキュー済みテクスチャ読み込みの下書き。
//! 根拠: 原典本体 0x00425190 / 0x00425a10 の計算トレース。

/// モデル要素モデル。要素 id は (添字 + 1) で表す（0 は無し）。
pub struct EntryData {
    pub is_a: bool,
    pub is_b: bool,
    pub name: Option<String>,
}

/// モデルモデル。
pub struct ModelData {
    pub count: usize,
    pub entries: Vec<Option<EntryData>>,
    pub name: String,
}

/// 子要素モデル。
pub struct ChildModel {
    pub id: u32,
}

/// 追加データモデル。
pub struct ExtraModel {
    pub controller: Option<u32>,
}

/// ノードモデル。
pub struct NodeModel {
    pub id: u32,
    /// (スロット, 要素 id) の装着記録。
    pub attached: Vec<(i32, u32)>,
    pub name: String,
    pub child: Option<ChildModel>,
}

/// 0x00425190 の所有者状態モデル。
pub struct LoadedState {
    /// 開始時にゼロ化されるペア。
    pub pair: [u32; 2],
    pub name: Option<String>,
    pub node: Option<NodeModel>,
    /// 大域カウンタのモデル（増減後に負なら 0 へ丸める）。
    pub counter: i64,
    /// 大域フラグ (+0) のモデル。
    pub global_flag: bool,
    pub events: Vec<String>,
    /// 生成されたノードが持つ子要素。
    pub node_child: Option<ChildModel>,
}

/// 0x00425190 のシーム。
pub struct ModelSeams {
    /// 読み込みに使う名前定数シーム。
    pub load_name_const: String,
    /// 名前一致判定の定数シーム。
    pub match_name_const: String,
    /// モデル読み込みシーム。成功で true。
    pub model_load: Box<dyn FnMut(&mut ModelData) -> bool>,
    /// 新規ノード生成シーム。
    pub new_node: Box<dyn FnMut() -> u32>,
    /// 後処理シーム。
    pub post_process: Box<dyn FnMut(u32)>,
    /// 子要素の追加データ化シーム。
    pub cast_extra: Box<dyn FnMut(u32) -> Option<ExtraModel>>,
    /// コントローラ通知シーム (対象, 名前)。
    pub notify: Box<dyn FnMut(u32, &str)>,
    /// プロパティ引きシーム (ノード, プロパティ番号) -> プロパティ id。
    pub find_prop: Box<dyn FnMut(u32, u32) -> Option<u32>>,
    /// プロパティ 0xb の比較対象 id シーム。
    pub prop_id_a: u32,
    /// プロパティ 0xa の比較対象 id シーム。
    pub prop_id_b: u32,
    /// プロパティ除去シーム。
    pub remove_prop: Box<dyn FnMut(u32, u32)>,
    /// 警告ログシーム（書式を除く引数列）。
    pub warn_log: Box<dyn FnMut(Vec<String>)>,
    /// 最終判定シーム。
    pub check_node: Box<dyn FnMut(u32) -> bool>,
    /// 最終呼び出しシーム (ノード, b, skip)。
    pub final_call: Box<dyn FnMut(u32, bool, bool)>,
}

/// 0x00425190: モデルを読み込みノードへ変換する。
pub fn load_model_into_node(
    state: &mut LoadedState,
    model: &mut ModelData,
    path: &str,
    a: bool,
    b: bool,
    seams: &mut ModelSeams,
) {
    state.pair = [0, 0];
    state.name = Some(path.to_string());
    if model.count == 0 {
        state.events.push("init_model".to_string());
        let _ = &seams.load_name_const;
        if !(seams.model_load)(model) {
            state.name = None;
            return;
        }
    }
    let mut found = false;
    let first_ok = matches!(model.entries.first(), Some(Some(e)) if e.is_a);
    if first_ok {
        let e = model.entries[0].as_ref().unwrap();
        let entry_id = 1u32;
        if let Some(name) = &e.name {
            if name == &seams.match_name_const {
                let id = (seams.new_node)();
                state.node = Some(NodeModel {
                    id,
                    attached: vec![(0, entry_id)],
                    name: String::new(),
                    child: state.node_child.take(),
                });
            } else {
                state.node = Some(NodeModel {
                    id: entry_id,
                    attached: Vec::new(),
                    name: name.clone(),
                    child: state.node_child.take(),
                });
            }
        } else {
            state.node = Some(NodeModel {
                id: entry_id,
                attached: Vec::new(),
                name: String::new(),
                child: state.node_child.take(),
            });
        }
    } else {
        let mut n: i32 = 0;
        let mut node: Option<NodeModel> = None;
        for (idx, e) in model.entries.iter().enumerate() {
            if let Some(e) = e {
                if e.is_a || e.is_b {
                    if node.is_none() {
                        let id = (seams.new_node)();
                        node = Some(NodeModel {
                            id,
                            attached: Vec::new(),
                            name: String::new(),
                            child: state.node_child.take(),
                        });
                    }
                    node.as_mut().unwrap().attached.push((n, idx as u32 + 1));
                    n += 1;
                    found = true;
                }
            }
        }
        if !found {
            return;
        }
        state.node = node;
    }
    let node_id = state.node.as_ref().unwrap().id;
    (seams.post_process)(node_id);
    if state.global_flag {
        let child = state.node.as_ref().unwrap().child.as_ref().map(|c| c.id);
        if let Some(child_id) = child {
            if let Some(extra) = (seams.cast_extra)(child_id) {
                if let Some(c) = extra.controller {
                    let node_name = state.node.as_ref().unwrap().name.clone();
                    if !node_name.is_empty() {
                        (seams.notify)(c, &node_name);
                    }
                }
            }
        }
    }
    let mut warn = false;
    state.counter += 1;
    if state.counter < 0 {
        state.counter = 0;
    }
    if let Some(p) = (seams.find_prop)(node_id, 0xb) {
        if p == seams.prop_id_a {
            (seams.remove_prop)(node_id, 0xb);
            warn = true;
        }
    }
    if let Some(p) = (seams.find_prop)(node_id, 0xa) {
        if p == seams.prop_id_b {
            (seams.remove_prop)(node_id, 0xa);
            warn = true;
        }
    }
    if warn {
        if !model.name.is_empty() {
            (seams.warn_log)(vec![model.name.clone(), path.to_string()]);
        } else {
            (seams.warn_log)(vec![path.to_string()]);
        }
    }
    state.counter -= 1;
    if state.counter < 0 {
        state.counter = 0;
    }
    if a {
        let mut skip = false;
        if b {
            skip = true;
        } else if (seams.check_node)(node_id) {
            skip = true;
        }
        (seams.final_call)(node_id, b, skip);
    }
}

/// 内部テクスチャモデル。
pub struct InnerTex {
    pub ty: i32,
}

/// テクスチャモデル。
pub struct TexModel {
    pub inner: Option<InnerTex>,
}

/// 0x00425a10 の所有者モデル。
pub struct QueuedTexture {
    /// 文脈 id (+0x18)。
    pub ctx_id: i32,
    /// キー A (+0x2c)。
    pub key_a: u32,
    /// キー B (+0x28)。
    pub key_b: u32,
    pub tex: Option<TexModel>,
    pub loaded: u8,
    pub flag2: bool,
    /// TLS ブロック値のモデル。
    pub tls_block: i32,
    pub events: Vec<String>,
}

/// 0x00425a10 のシーム。
pub struct TexSeams {
    /// キー A 解決シーム。
    pub resolve_a: Box<dyn FnMut(u32) -> Option<TexModel>>,
    /// キー B 解決シーム。
    pub resolve_b: Box<dyn FnMut(u32) -> Option<TexModel>>,
    /// アーカイブファイル取得シーム。ファイル名を返す。
    pub archive_open: Box<dyn FnMut() -> Option<String>>,
    /// 特殊名判定シーム。
    pub is_special_name: Box<dyn FnMut(&str) -> bool>,
    /// 生成 A シーム。
    pub create_a: Box<dyn FnMut(&str) -> TexModel>,
    /// 生成 B シーム。
    pub create_b: Box<dyn FnMut(&str) -> TexModel>,
    /// キー A 要素のフィールド引きシーム。
    pub entry_fields: Box<dyn FnMut(u32) -> (u32, u32)>,
}

/// 0x00425a10: キュー済みテクスチャを読み込む。文脈タグは所有者の id。
pub fn load_queued_texture(q: &mut QueuedTexture, seams: &mut TexSeams) {
    q.events.push(format!("ctx_enter:{}", q.ctx_id));
    if q.key_a != 0 {
        q.tex = (seams.resolve_a)(q.key_a);
    } else if q.key_b != 0 {
        q.tex = (seams.resolve_b)(q.key_b);
    }
    if q.tex.is_some() {
        q.loaded = 1;
        if let Some(inner) = &q.tex.as_ref().unwrap().inner {
            let t = inner.ty;
            if t == 3 && !q.flag2 {
                q.events.push("prepare".to_string());
            }
        }
        return;
    }
    if let Some(name) = (seams.archive_open)() {
        let old = q.tls_block;
        if q.flag2 {
            q.tls_block = 1;
        }
        q.events.push(format!("tls_during:{}", q.tls_block));
        if (seams.is_special_name)(&name) {
            q.events.push(format!("create_a:{name}"));
            q.tex = Some((seams.create_a)(&name));
        } else {
            q.events.push(format!("create_b:{name}"));
            q.tex = Some((seams.create_b)(&name));
        }
        q.tls_block = old;
    } else if q.key_a != 0 {
        let (f1, f2) = (seams.entry_fields)(q.key_a);
        q.events.push(format!(
            "error_a:{}:{}",
            f1 & 0x7fff_ffff,
            f2 & 0x3fff_ffff
        ));
    } else if q.key_b != 0 {
        q.events.push(format!("error_b:{}", q.key_b));
    }
}

#[cfg(test)]
#[path = "d03_tests.rs"]
mod tests;
