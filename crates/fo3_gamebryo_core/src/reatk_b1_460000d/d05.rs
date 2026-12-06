//! d05: 0x0047eae0, 0x00470190, 0x004655b0 の下書き。
//! 未同定の呼び出し先・全域値は named seam（トレイト／引数）として差し込む。

// ---------- 0x0047eae0: 所持品チェック ----------

/// コンテナ項目。
#[derive(Clone, Copy, Debug)]
pub struct ContainerItem {
    /// フォームトークン。
    pub form: Option<usize>,
    /// 個数。
    pub count: i32,
}

/// 項目エントリ。
#[derive(Clone, Copy, Debug)]
pub struct EntryInfo {
    /// フォームトークン。
    pub form: usize,
    /// 個数。
    pub count: i32,
}

/// チェック対象データ。
#[derive(Clone, Debug)]
pub struct CheckData {
    /// 所有者から得たコンテナの項目列（所有者不在なら None）。
    /// 原典は所有者不在でもコンテナを参照する（未定義動作）ため、
    /// ここでは None の場合ループを空として扱う（記録のみ）。
    pub owner_container: Option<Vec<Option<ContainerItem>>>,
    /// エントリ列（空要素で走査終了）。
    pub entries: Vec<Option<EntryInfo>>,
}

/// 候補参照。
#[derive(Clone, Copy, Debug)]
pub struct CandidateInfo {
    /// 参照トークン。
    pub id: usize,
    /// 行為者かどうか。
    pub is_actor: bool,
}

/// 0x0047eae0 が使う外部呼び出しの seam 群。
pub trait InvSeams {
    /// ID指定のチェック。
    fn check_by_id(&mut self, id: u32) -> bool;
    /// カテゴリ適合チェック。
    fn category_check(&mut self, form: usize, category: i32) -> bool;
    /// フォームからエントリを引く。
    fn find_entry(&mut self, form: usize, unused: i32, form_id: u32) -> Option<EntryInfo>;
    /// フォームのカテゴリ値。
    fn category_of(&mut self, form: usize) -> i32;
    /// 行為者のプロセス取得。
    fn actor_process(&mut self, actor: Option<usize>) -> Option<usize>;
    /// 項目の通知。
    fn notify_item(&mut self, process: usize, form: usize);
}

/// フォーム受入判定: 完全一致指定があれば同一性のみ、無ければカテゴリ必須。
fn accept_form(
    form: usize,
    exact: Option<usize>,
    category: i32,
    seams: &mut dyn InvSeams,
) -> bool {
    if let Some(exact) = exact {
        return form == exact;
    }
    if category == 0 {
        return false;
    }
    seams.category_check(form, category)
}

/// 0x0047eae0: コンテナを走査して必要数に達するかを確認する。
/// エントリが引けないフォームはカテゴリ値を出力して即真、
/// 基礎個数が負なら出力せず即真、という原典の早期リターンをそのまま踏襲する。
#[allow(clippy::too_many_arguments)]
pub fn check_inventory(
    data: &CheckData,
    exact: Option<usize>,
    category: i32,
    required: i32,
    out: &mut i32,
    form_id: u32,
    candidate: Option<CandidateInfo>,
    seams: &mut dyn InvSeams,
) -> bool {
    let mut total: i32 = 0;
    if form_id != 0 {
        return seams.check_by_id(form_id);
    }
    let actor = match candidate {
        Some(c) if c.is_actor => Some(c.id),
        _ => None,
    };
    if let Some(items) = &data.owner_container {
        let len = items.len();
        for idx in 0..len {
            let node = items[idx];
            let is_last = idx + 1 == len;
            let item = match node {
                None if is_last => break,
                None => continue,
                Some(it) => it,
            };
            let form = match item.form {
                None => continue,
                Some(f) => f,
            };
            if !accept_form(form, exact, category, seams) {
                continue;
            }
            let entry = seams.find_entry(form, 1, 0);
            match entry {
                None => {
                    if let Some(proc_) = seams.actor_process(actor) {
                        seams.notify_item(proc_, form);
                    }
                    *out = seams.category_of(form);
                    return true;
                }
                Some(entry) => {
                    let base_count = item.count;
                    if base_count < 0 {
                        return true;
                    }
                    total += base_count + entry.count;
                    if let Some(proc_) = seams.actor_process(actor) {
                        seams.notify_item(proc_, entry.form);
                    }
                    *out = seams.category_of(entry.form);
                }
            }
        }
    }
    if total >= required {
        return true;
    }
    if let Some(exact) = exact {
        if let Some(entry) = seams.find_entry(exact, 1, 0) {
            if entry.count >= required {
                if let Some(proc_) = seams.actor_process(actor) {
                    seams.notify_item(proc_, entry.form);
                }
                *out = seams.category_of(entry.form);
                return true;
            }
        }
    } else {
        for node in &data.entries {
            let item = match node {
                None => break,
                Some(it) => it,
            };
            if category != 0 && seams.category_check(item.form, category) && item.count >= required {
                if let Some(proc_) = seams.actor_process(actor) {
                    seams.notify_item(proc_, item.form);
                }
                *out = seams.category_of(item.form);
                return true;
            }
        }
    }
    false
}

// ---------- 0x00470190: テクスチャ使用レポート出力 ----------

/// 使用マップの1要素。
#[derive(Clone, Copy, Debug)]
pub struct UsageEntryPair {
    /// エントリトークン。
    pub entry: Option<usize>,
    /// 使用情報トークン。
    pub usage: Option<usize>,
}

/// 0x00470190 が使う外部呼び出しの seam 群。
pub trait WriteSeams {
    /// ファイルを開く。
    fn file_open(&mut self, path: &str, mode: i32, buffer: i32, flag: bool) -> usize;
    /// ファイルのオープン確認。
    fn file_open_check(&mut self, file: usize, a: bool, b: bool) -> bool;
    /// ファイルを閉じる。
    fn file_close(&mut self, file: usize);
    /// テクスチャへの動的キャスト。
    fn dyn_cast_texture(&mut self, entry: usize) -> Option<usize>;
    /// 使用情報の書き出し。
    fn write_usage(&mut self, texture: usize, usage: usize, file: usize);
}

/// 0x00470190: ファイルが開ければ使用マップの全要素について、
/// テクスチャと使用情報が揃ったものだけを書き出す。
pub fn write_usage_report(
    entries: &[UsageEntryPair],
    path: &str,
    seams: &mut dyn WriteSeams,
) -> bool {
    let mut success = false;
    let file = seams.file_open(path, 1, 0x400, true);
    if seams.file_open_check(file, false, false) {
        success = true;
        for pair in entries {
            let texture = match pair.entry {
                Some(e) => seams.dyn_cast_texture(e),
                None => None,
            };
            if let (Some(tex), Some(usage)) = (texture, pair.usage) {
                seams.write_usage(tex, usage, file);
            }
        }
        seams.file_close(file);
    }
    success
}

// ---------- 0x004655b0: 輪郭ポリゴンの組み立て ----------

/// 3次元点。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point3 {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
}

/// 近接判定の許容誤差（原典の全域定数 0.01）。
pub const CLOSE_EPS: f32 = 0.01;

/// 成分ごとの近接判定（原典ヘルパの定義どおり）。
fn close_to(a: &Point3, b: &Point3, eps: f32) -> bool {
    (a.x - b.x).abs() <= eps && (a.y - b.y).abs() <= eps && (a.z - b.z).abs() <= eps
}

/// ポリゴン。
#[derive(Clone, Debug)]
pub struct Poly {
    /// ポリゴントークン。
    pub id: usize,
    /// 頂点列。
    pub points: Vec<Point3>,
}

/// ポリゴン一覧の保管。
#[derive(Clone, Debug, Default)]
pub struct PolyStore {
    /// ポリゴン列（先頭が最新）。
    pub polys: Vec<Poly>,
    /// 次のトークン。
    pub next_id: usize,
}

/// 0x004655b0 が使う外部呼び出しの seam 群。
pub trait OutlineSeams {
    /// セルの地形取得。
    fn land_of(&mut self, cell: usize) -> usize;
    /// ブロックのワールドオフセット。
    fn world_offset(&mut self, land: usize, block: i32) -> Point3;
    /// セルの高さ。
    fn cell_height(&mut self, cell: usize) -> f32;
    /// ポリゴン処理 A。
    fn poly_process_a(&mut self, id: usize);
    /// ポリゴン処理 B。
    fn poly_process_b(&mut self, id: usize);
    /// 輪郭の破棄。
    fn discard_outline(&mut self, count: usize);
    /// ポリゴンの破棄。
    fn discard_poly(&mut self, id: usize);
    /// ポリゴン同士の重なり判定。
    fn polygons_overlap(&mut self, a: usize, b: usize) -> bool;
}

/// 区間列から2点を取り除く（原典の範囲削除に対応）。
fn remove_pair(segments: &mut Vec<Point3>, index: usize) {
    segments.drain(index..index + 2);
}

/// 0x004655b0: 残りの区間列から輪郭を組み立て、閉じた輪郭はポリゴン化し、
/// 最後に重なるポリゴンの重複を取り除く。メモリタグ 0x1D のスコープで実行する。
/// 区間列の末尾で相方を欠く読みは原典では範囲外参照（未定義動作）のため、
/// ここでは走査を打ち切る（記録のみ）。
pub fn build_outlines(
    segments: &mut Vec<Point3>,
    cell: usize,
    store: &mut PolyStore,
    tag: &mut i32,
    seams: &mut dyn OutlineSeams,
) {
    let saved = *tag;
    *tag = 0x1d;
    while !segments.is_empty() {
        if segments.len() < 2 {
            break;
        }
        let mut outline: Vec<Point3> = Vec::new();
        outline.push(segments[0]);
        outline.push(segments[1]);
        remove_pair(segments, 0);
        let mut bfound = true;
        let mut bclosed = false;
        while bfound {
            bfound = false;
            let mut i = 0usize;
            while i < segments.len() {
                if i + 1 >= segments.len() {
                    break;
                }
                let v0 = segments[i];
                let v1 = segments[i + 1];
                let last = *outline.last().unwrap();
                let first = outline[0];
                let second_last = outline[outline.len() - 2];
                let second = outline[1];
                if close_to(&v0, &last, CLOSE_EPS)
                    && !close_to(&v1, &first, CLOSE_EPS)
                    && !close_to(&v1, &second_last, CLOSE_EPS)
                {
                    outline.push(v1);
                    remove_pair(segments, i);
                    bfound = true;
                    break;
                } else if close_to(&v1, &last, CLOSE_EPS)
                    && !close_to(&v0, &first, CLOSE_EPS)
                    && !close_to(&v0, &second_last, CLOSE_EPS)
                {
                    outline.push(v0);
                    remove_pair(segments, i);
                    bfound = true;
                    break;
                } else if close_to(&v0, &first, CLOSE_EPS)
                    && !close_to(&v1, &last, CLOSE_EPS)
                    && !close_to(&v1, &second, CLOSE_EPS)
                {
                    outline.insert(0, v1);
                    remove_pair(segments, i);
                    bfound = true;
                    break;
                } else if close_to(&v1, &first, CLOSE_EPS)
                    && !close_to(&v0, &last, CLOSE_EPS)
                    && !close_to(&v0, &second, CLOSE_EPS)
                {
                    outline.insert(0, v0);
                    remove_pair(segments, i);
                    bfound = true;
                    break;
                } else if (close_to(&v0, &last, CLOSE_EPS) && close_to(&v1, &first, CLOSE_EPS))
                    || (close_to(&v0, &first, CLOSE_EPS) && close_to(&v1, &last, CLOSE_EPS))
                {
                    bclosed = true;
                    i += 2;
                } else {
                    i += 2;
                }
            }
        }
        let land = seams.land_of(cell);
        let off_x = seams.world_offset(land, 0).x;
        let land2 = seams.land_of(cell);
        let off_y = seams.world_offset(land2, 0).y;
        let height = seams.cell_height(cell);
        let _world_translate = Point3 { x: off_x, y: off_y, z: height };
        if bclosed {
            let id = store.next_id;
            store.next_id += 1;
            if outline.len() > 2 {
                seams.poly_process_a(id);
                seams.poly_process_b(id);
                store.polys.insert(0, Poly { id, points: outline });
            } else {
                seams.discard_poly(id);
            }
        } else {
            seams.discard_outline(outline.len());
        }
    }
    if !store.polys.is_empty() {
        let snapshot: Vec<usize> = store.polys.iter().map(|p| p.id).collect();
        for id in snapshot {
            if !store.polys.iter().any(|p| p.id == id) {
                continue;
            }
            let mut remove = false;
            for other in store.polys.iter().map(|p| p.id).collect::<Vec<_>>() {
                if other != id && seams.polygons_overlap(id, other) {
                    remove = true;
                    break;
                }
            }
            if remove {
                store.polys.retain(|p| p.id != id);
            }
        }
    }
    *tag = saved;
}
