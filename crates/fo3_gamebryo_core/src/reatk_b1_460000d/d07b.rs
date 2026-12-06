//! d07b: 0x00466b80 の下書き。
//! 未同定の呼び出し先・全域値は named seam として差し込む。

// ---------- 0x00466b80: 水境界の抽出 ----------

/// 水面点。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WPoint {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
}

/// 地形データ。
#[derive(Clone, Debug)]
pub struct TerrainData {
    /// 頂点表（グループ×頂点列）。None は原典ではヌル参照（未定義動作）となるため、
    /// その場合は三角形走査自体を行わない（記録のみ）。
    pub vertices: Option<[Vec<WPoint>; 4]>,
    /// 高さオフセット。
    pub height_offset: f32,
}

/// 0x00466b80 が使う外部呼び出しの seam 群。
pub trait WaterSeams {
    /// セルの地形取得。
    fn terrain_id(&mut self, cell: usize) -> Option<usize>;
    /// セルの水位取得。
    fn water_height(&mut self, cell: usize) -> f32;
    /// 地形データの取得。
    fn terrain_data(&mut self, terrain: usize) -> Option<TerrainData>;
    /// 地形データの構築（構築後のデータ）。
    fn terrain_build(&mut self, terrain: usize, arg: i32) -> Option<TerrainData>;
    /// 地形データの解放。
    fn terrain_release(&mut self, terrain: usize);
    /// セルのワールド取得。
    fn world_of(&mut self, cell: usize) -> Option<usize>;
    /// ワールドのチェック。
    fn world_check(&mut self, world: usize) -> bool;
    /// 点のフラグ取得。
    fn point_flag(&mut self, cell: usize, p: &WPoint) -> i32;
    /// 区間と水面の交差（結果コードと交点）。
    fn segment_plane(&mut self, a: &WPoint, b: &WPoint, water: f32) -> (i32, WPoint);
    /// 比較子つき検索（見つからなければ -1）。
    fn find_with_comparator(&mut self, group: &[WPoint], p: &WPoint) -> i32;
    /// グループの整列（比較子は辺で切り替わる）。
    fn sort_group(&mut self, side: usize, group: &mut Vec<WPoint>, comparator_a: bool);
}

/// 境界グループへの振り分け（原典ヘルパの定義どおり）。
fn add_boundary(groups: &mut [Vec<WPoint>; 4], a: i32, b: i32, point: WPoint) {
    if a & 1 != 0 && b & 1 != 0 {
        groups[0].push(point);
    } else if a & 2 != 0 && b & 2 != 0 {
        groups[1].push(point);
    } else if a & 4 != 0 && b & 4 != 0 {
        groups[2].push(point);
    } else if a & 8 != 0 && b & 8 != 0 {
        groups[3].push(point);
    }
}

/// 水面による分類: d = z - water で、負なら 2、正なら 1、0 なら 0。
fn classify(p: &WPoint, water: f32) -> i32 {
    let d = p.z - water;
    if d < 0.0 {
        2
    } else if d > 0.0 {
        1
    } else {
        0
    }
}

/// フラグ値ごとの境界グループ対への追加（p1/p2 用、分類＋重複チェック）。
fn flag_append(
    groups: &mut [Vec<WPoint>; 4],
    flag: i32,
    p: &WPoint,
    water: f32,
) {
    let pair: (usize, usize) = match flag {
        9 => (0, 3),
        10 => (1, 3),
        5 => (0, 2),
        6 => (1, 2),
        _ => return,
    };
    if classify(p, water) == 2 {
        let mut q = *p;
        q.z = water;
        if !groups[pair.0].contains(&q) {
            groups[pair.0].push(q);
        }
        if !groups[pair.1].contains(&q) {
            groups[pair.1].push(q);
        }
    }
}

/// 末尾から n 個を取り除く。
fn remove_last_n(points: &mut Vec<WPoint>, n: u16) {
    for _ in 0..n {
        points.pop();
    }
}

/// 0x00466b80: 地形の全三角形を水面で切り、交点を全域点列へ集め、
/// 辺フラグに応じて境界グループへ振り分け、最後にグループを整列して点列へ戻す。
/// 全域点列は d05 の区間列と同一の全域（呼び出し側で共有される）。
#[allow(clippy::too_many_arguments)]
pub fn extract_water_boundaries(
    cell: usize,
    points: &mut Option<Vec<WPoint>>,
    table: &[u16],
    seams: &mut dyn WaterSeams,
) {
    let terrain = seams.terrain_id(cell);
    let water = seams.water_height(cell);
    match points {
        None => *points = Some(Vec::new()),
        Some(p) => p.clear(),
    }
    let terrain = match terrain {
        None => return,
        Some(t) => t,
    };
    let mut data = seams.terrain_data(terrain);
    let had_data = matches!(&data, Some(d) if d.vertices.is_some());
    if !had_data {
        if let Some(built) = seams.terrain_build(terrain, 0) {
            data = Some(built);
        }
    }
    let mut groups: [Vec<WPoint>; 4] = Default::default();
    let mut height_offset: f32 = 0.0;
    let mut offset = false;
    if let Some(world) = seams.world_of(cell) {
        if let Some(world2) = seams.world_of(cell) {
            let _ = world;
            if seams.world_check(world2) {
                height_offset = data.as_ref().map(|d| d.height_offset).unwrap_or(0.0);
                offset = true;
            }
        }
    }
    if let Some(d) = &data {
        if let Some(vertices) = &d.vertices {
            for group in 0..4usize {
                for index in 0..1019usize {
                    let a = table[index] as usize;
                    let b = table[index + 1] as usize;
                    let c = table[index + 2] as usize;
                    let mut p1 = vertices[group][a];
                    let mut p2 = vertices[group][b];
                    let mut p3 = vertices[group][c];
                    if offset {
                        p1.z += height_offset;
                        p2.z += height_offset;
                        p3.z += height_offset;
                    }
                    if p1 == p2 || p1 == p3 || p2 == p3 {
                        continue;
                    }
                    let mut count: u16 = 0;
                    let mut endpoint = false;
                    let mut coplanar = false;
                    let flag1 = seams.point_flag(cell, &p1);
                    let flag2 = seams.point_flag(cell, &p2);
                    let flag3 = seams.point_flag(cell, &p3);
                    let pts = points.as_mut().unwrap();
                    let (result, intersection) = seams.segment_plane(&p1, &p2, water);
                    if result == 1 {
                        if p1 == intersection || p2 == intersection {
                            endpoint = true;
                        }
                        pts.push(intersection);
                        count = 1;
                        add_boundary(&mut groups, flag1, flag2, intersection);
                    } else if result == -1 {
                        coplanar = true;
                        pts.push(p1);
                        pts.push(p2);
                        count = 2;
                    }
                    let (result, intersection) = seams.segment_plane(&p1, &p3, water);
                    if result == 1 {
                        let mut add = true;
                        if p1 == intersection || p3 == intersection {
                            if endpoint || coplanar {
                                add = false;
                            } else {
                                endpoint = true;
                            }
                        }
                        if add {
                            pts.push(intersection);
                            count += 1;
                            add_boundary(&mut groups, flag1, flag3, intersection);
                        }
                    } else if result == -1 {
                        coplanar = true;
                        remove_last_n(pts, count);
                        pts.push(p1);
                        pts.push(p3);
                        count = 2;
                    }
                    let (result, intersection) = seams.segment_plane(&p2, &p3, water);
                    if result == 1 {
                        let mut add = true;
                        if p2 == intersection || (p3 == intersection && (endpoint || coplanar)) {
                            add = false;
                        }
                        if add {
                            pts.push(intersection);
                            count += 1;
                            add_boundary(&mut groups, flag2, flag3, intersection);
                        }
                    } else if result == -1 {
                        remove_last_n(pts, count);
                        pts.push(p2);
                        pts.push(p3);
                        count = 2;
                    }
                    if count != 2 {
                        remove_last_n(pts, count);
                    }
                    flag_append(&mut groups, flag1, &p1, water);
                    flag_append(&mut groups, flag2, &p2, water);
                    // p3 は flag 6 の場合だけ比較子つき検索を使う（原典の非対称性どおり）。
                    if flag3 == 6 {
                        if classify(&p3, water) == 2 {
                            let mut q = p3;
                            q.z = water;
                            if seams.find_with_comparator(&groups[1], &q) == -1 {
                                groups[1].push(q);
                            }
                            if seams.find_with_comparator(&groups[2], &q) == -1 {
                                groups[2].push(q);
                            }
                        }
                    } else {
                        flag_append(&mut groups, flag3, &p3, water);
                    }
                }
            }
        }
    }
    if !had_data {
        seams.terrain_release(terrain);
    }
    for side in 0..4usize {
        seams.sort_group(side, &mut groups[side], side < 2);
        let n = groups[side].len();
        let mut i = 0usize;
        while i < n {
            if n > i + 1 {
                let first = groups[side][i];
                let second = groups[side][i + 1];
                points.as_mut().unwrap().push(first);
                points.as_mut().unwrap().push(second);
            }
            i += 2;
        }
    }
}
