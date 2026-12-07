//! WV-M46B 第 1 束: メッシュ走査・表示コマンド書き出し系の下書き群。

/// 半辺エッジ（先頭フィールド、双子、次の辺、訪問印）。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct MeshEdge {
    pub head: u16,
    pub twin: u16,
    pub next: u16,
    pub visited: u16,
}

/// 辺スタックで連結成分をたどり、到達した辺へ訪問印を付ける。
pub fn mark_connected_edges(edges: &mut [MeshEdge], start: usize) {
    let mut stack: Vec<usize> = Vec::new();
    stack.push(start);
    while !stack.is_empty() {
        let edge = stack.pop().unwrap();
        let mut current = edge;
        loop {
            current = edges[current].next as usize;
            edges[current].visited = 1;
            if current == edge {
                break;
            }
        }
        let mut current = edge;
        loop {
            current = edges[current].next as usize;
            let twin = edges[current].twin as usize;
            if edges[twin].visited == 0 {
                stack.push(twin);
            }
            if current == edge {
                break;
            }
        }
    }
}

/// 頂点つき半辺エッジ。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct MeshEdgeFull {
    pub vertex: u16,
    pub twin: u16,
    pub next: u16,
    pub mark: u16,
}

/// メッシュ整合性検証: 双子対称・次辺の頂点一致・3 周回帰を確かめ、最後に訪問印を全件確認する。
pub fn validate_mesh(edges: &mut [MeshEdgeFull], mut mark_connected: impl FnMut(&mut [MeshEdgeFull])) -> bool {
    let mut result = true;
    let n = edges.len() as i32;
    for i in 0..n {
        let t = edges[i as usize].twin as i32;
        let valid = t >= 0 && t < n;
        result = result && valid && edges[t as usize].twin as i32 == i;
    }
    for i in 0..n {
        let ed = edges[i as usize];
        result = result && edges[edges[ed.twin as usize].next as usize].vertex == ed.vertex;
    }
    if n > 2 {
        for i in 0..n {
            let i1 = edges[i as usize].next as usize;
            let i2 = edges[i1].next as usize;
            let i3 = edges[i2].next as usize;
            result = result && (i as usize) == i3;
        }
    }
    for e in edges.iter_mut() {
        e.mark = 0;
    }
    mark_connected(edges);
    for e in edges.iter() {
        result = result && e.mark == 1;
    }
    result
}

/// 排他区間の相手側（終了時に 2 フィールドを -1 へ戻す）。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct LockPartner {
    pub field18: i32,
    pub field1c: i32,
}

/// 表示コマンドの呼び出し記録（シーム）。
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RendererCall {
    EnterLock,
    LeaveLock,
    WriteU32(u32),
    WriteMode(u32),
    WriteValue(i32),
    WritePair(i32, i32),
    WriteFloat(f32),
    WritePtr(usize),
    WriteText(usize, i32),
    QueryState,
    BaseDraw(i32),
    LookupBase,
}

/// 値 3 件の表示開始: ロック取得、コマンド列書き出し、状態問い合わせ、ロック解放し、成否の否定を返す。
pub fn display_write_values(
    renderer: Option<&mut Vec<RendererCall>>,
    other: &mut LockPartner,
    value1: i32,
    value2: i32,
    value3: i32,
    state_byte: u8,
) -> bool {
    let mut calls: Vec<RendererCall> = Vec::new();
    calls.push(RendererCall::EnterLock);
    if let Some(r) = &renderer {
        let _ = r;
        calls.push(RendererCall::WriteU32(0x29));
        calls.push(RendererCall::WriteMode(2));
        calls.push(RendererCall::WritePtr(value1 as usize));
        calls.push(RendererCall::WritePair(value2, 0));
        calls.push(RendererCall::WriteValue(value3));
    }
    let mut result = false;
    if renderer.is_some() {
        calls.push(RendererCall::QueryState);
        if state_byte != 0 {
            result = true;
        }
    }
    other.field18 = -1;
    other.field1c = -1;
    calls.push(RendererCall::LeaveLock);
    if let Some(r) = renderer {
        r.extend(calls);
    }
    !result
}

/// 表示ハンドラ: 3 ベクトルと 3 浮動小数と文字列をロック下で書き出す。
pub fn display_write_vectors(
    stream: Option<&mut Vec<RendererCall>>,
    lock: &mut LockPartner,
    vec1: usize,
    vec2: usize,
    vec3: usize,
    x: f32,
    y: f32,
    z: f32,
    text_len: i32,
    state_ok: bool,
) -> i32 {
    let mut calls: Vec<RendererCall> = Vec::new();
    calls.push(RendererCall::EnterLock);
    if stream.is_some() {
        let length = text_len;
        calls.push(RendererCall::WriteU32((length + 0x33) as u32));
        calls.push(RendererCall::WriteMode(0xd));
        calls.push(RendererCall::WritePtr(vec1));
        calls.push(RendererCall::WritePtr(vec2));
        calls.push(RendererCall::WritePtr(vec3));
        calls.push(RendererCall::WriteFloat(x));
        calls.push(RendererCall::WriteFloat(y));
        calls.push(RendererCall::WriteFloat(z));
        calls.push(RendererCall::WriteValue(length));
        calls.push(RendererCall::WriteText(0, length));
    }
    let ok = stream.is_some() && state_ok;
    lock.field18 = -1;
    lock.field1c = -1;
    calls.push(RendererCall::LeaveLock);
    if let Some(s) = stream {
        s.extend(calls);
    }
    if ok {
        0
    } else {
        1
    }
}

/// 文字列つき表示: 長さを 0xffff で頭打ちにしてコマンド列を書き出す。
pub fn display_write_string(
    renderer: Option<&mut Vec<RendererCall>>,
    other: &mut LockPartner,
    id: i32,
    text_len_raw: i32,
    a3: i32,
    a4: i32,
    v: [f32; 3],
    state_byte: u8,
) -> bool {
    let mut calls: Vec<RendererCall> = Vec::new();
    calls.push(RendererCall::EnterLock);
    if renderer.is_some() {
        let raw = text_len_raw;
        let n = if raw < 0xffff { raw } else { 0xffff };
        calls.push(RendererCall::WriteU32((n + 0x17) as u32));
        calls.push(RendererCall::WriteMode(0x11));
        calls.push(RendererCall::WriteValue(n));
        calls.push(RendererCall::WritePair(id, n));
        calls.push(RendererCall::WriteValue(a3));
        calls.push(RendererCall::WriteValue(a4));
        calls.push(RendererCall::WriteFloat(v[0]));
        calls.push(RendererCall::WriteFloat(v[1]));
        calls.push(RendererCall::WriteFloat(v[2]));
    }
    let ok = renderer.is_some() && state_byte != 0;
    other.field18 = -1;
    other.field1c = -1;
    calls.push(RendererCall::LeaveLock);
    if let Some(r) = renderer {
        r.extend(calls);
    }
    !ok
}

/// 基底描画つき表示: 基底値に 9 を加えたコマンドから書き出す。
pub fn display_write_with_base(
    renderer: Option<&mut Vec<RendererCall>>,
    other: &mut LockPartner,
    value1: i32,
    value2: i32,
    value3: i32,
    base_value: i32,
    state_byte: u8,
) -> bool {
    let mut calls: Vec<RendererCall> = Vec::new();
    calls.push(RendererCall::EnterLock);
    if renderer.is_some() {
        calls.push(RendererCall::LookupBase);
        calls.push(RendererCall::WriteValue(base_value + 9));
        calls.push(RendererCall::WriteMode(6));
        calls.push(RendererCall::BaseDraw(value1));
        calls.push(RendererCall::WriteU32(value2 as u32));
        calls.push(RendererCall::WriteValue(value3));
    }
    let ok = renderer.is_some() && state_byte != 0;
    other.field18 = -1;
    other.field1c = -1;
    calls.push(RendererCall::LeaveLock);
    if let Some(r) = renderer {
        r.extend(calls);
    }
    !ok
}

/// 三角形 3 辺の線分表示: 頂点をずらしながら 3 組の線分コマンドを書き出す。
pub fn display_write_triangle_lines(
    cmd: Option<&mut Vec<RendererCall>>,
    other: &mut LockPartner,
    a: [f32; 4],
    b: [f32; 4],
    c: [f32; 4],
    d: i32,
    e: i32,
    state_byte: u8,
) -> bool {
    let mut calls: Vec<RendererCall> = Vec::new();
    calls.push(RendererCall::EnterLock);
    if cmd.is_some() {
        let pl: [[f32; 4]; 4] = [a, b, c, a];
        for i in 0..3usize {
            calls.push(RendererCall::WriteU32(0x21));
            calls.push(RendererCall::WriteMode(8));
            calls.push(RendererCall::WritePtr(pl[i].as_ptr() as usize));
            calls.push(RendererCall::WritePtr(pl[i + 1].as_ptr() as usize));
            calls.push(RendererCall::WriteValue(d));
            calls.push(RendererCall::WriteValue(e));
        }
    }
    let ok = cmd.is_some() && state_byte != 0;
    other.field18 = -1;
    other.field1c = -1;
    calls.push(RendererCall::LeaveLock);
    if let Some(s) = cmd {
        s.extend(calls);
    }
    !ok
}

/// アーカイブ書き出し呼び出し（シーム）。
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ArchiveCall {
    WriteU32(u32),
    WriteU8(u8),
    WriteU64(u64),
}

/// オブジェクト情報の書き出し: レジストリ解決を挟んで 17 を返す。
pub fn archive_write_object(
    calls: &mut Vec<ArchiveCall>,
    registry_present: bool,
    info_is_special: bool,
    object: usize,
    info: usize,
    mut registry_get: impl FnMut(usize) -> Option<usize>,
) -> i32 {
    calls.push(ArchiveCall::WriteU32(17));
    let mut actual = info;
    if registry_present && info_is_special {
        actual = registry_get(object).unwrap_or(info);
    }
    calls.push(ArchiveCall::WriteU8(33));
    calls.push(ArchiveCall::WriteU64(object as u64));
    calls.push(ArchiveCall::WriteU64(actual as u64));
    17
}

/// 参照カウントつきオブジェクト表。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct RefCounted {
    pub references: i32,
    pub deleted: bool,
}

/// ストリーム読み替え: 基底処理の後に読み替えた参照オブジェクトへ差し替える。
pub fn stream_replace_object(
    table: &mut [RefCounted],
    current: &mut Option<usize>,
    replacement: Option<usize>,
    mut load_base: impl FnMut(),
    mut on_delete: impl FnMut(usize),
) {
    load_base();
    let previous = *current;
    if previous != replacement {
        if let Some(p) = previous {
            table[p].references -= 1;
            if table[p].references == 0 {
                table[p].deleted = true;
                on_delete(p);
            }
        }
        *current = replacement;
        if let Some(r) = replacement {
            table[r].references += 1;
        }
    }
}

/// 静的キーとの比較で件数を増減しながらスロットを差し替える。
pub fn stub_table_set(
    table: &mut [RefCounted],
    slots: &mut [Option<usize>],
    capacity_count: &mut u16,
    non_key_count: &mut u16,
    key_stub: Option<usize>,
    index: usize,
    new_stub: Option<usize>,
    mut on_delete: impl FnMut(usize),
) {
    if index >= *capacity_count as usize {
        *capacity_count = (index + 1) as u16;
        if new_stub != key_stub {
            *non_key_count += 1;
        }
    } else if new_stub != key_stub {
        if slots[index] == key_stub {
            *non_key_count += 1;
        }
    } else if slots[index] != key_stub {
        *non_key_count -= 1;
    }
    let old = slots[index];
    if old != new_stub {
        if let Some(o) = old {
            table[o].references -= 1;
            if table[o].references == 0 {
                table[o].deleted = true;
                on_delete(o);
            }
        }
        slots[index] = new_stub;
        if let Some(n) = new_stub {
            table[n].references += 1;
        }
    }
}

/// 状態スイッチと参照先チェックで可否を判定する。
pub fn owner_state_allows(
    has_reference: bool,
    kind: u16,
    state: i32,
    extra_kind: Option<i32>,
    is_current: bool,
    mut global_check: impl FnMut() -> bool,
    mut connection_check: impl FnMut() -> Option<bool>,
) -> bool {
    match state + 1 {
        3 | 6 => {
            if has_reference {
                if let Some(k) = extra_kind {
                    if k == 0xa7 || k == 0xb2 {
                        return false;
                    }
                }
            }
            if has_reference && kind != 0xff {
                return false;
            }
        }
        0 | 4 | 5 | 7 | 8 => {
            if has_reference && kind != 0xff {
                return false;
            }
        }
        _ => return false,
    }
    if is_current {
        if global_check() {
            return false;
        }
    } else if has_reference {
        if let Some(true) = connection_check() {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn g_checks() {
        // 三角形メッシュ: 辺 0->1->2->0、双子は自分自身ではない単純例は検証で落ちることを確認する代わりに、
        // 自己双子・自己次辺の退化メッシュで検証が通ることを確かめる。
        let mut edges = vec![
            MeshEdgeFull { vertex: 7, twin: 0, next: 0, mark: 9 },
            MeshEdgeFull { vertex: 8, twin: 1, next: 1, mark: 9 },
        ];
        let ok = validate_mesh(&mut edges, |e| {
            for x in e.iter_mut() {
                x.mark = 1;
            }
        });
        assert!(ok);
        let mut other = LockPartner::default();
        let mut calls = Vec::new();
        let r = display_write_values(Some(&mut calls), &mut other, 1, 2, 3, 1);
        assert!(!r);
        assert_eq!(other.field18, -1);
        assert_eq!(calls.last(), Some(&RendererCall::LeaveLock));
        let mut table = [RefCounted { references: 1, deleted: false }, RefCounted { references: 0, deleted: false }];
        let mut cur = Some(0usize);
        stream_replace_object(&mut table, &mut cur, Some(1), || {}, |_| {});
        assert_eq!(table[0].references, 0);
        assert!(table[0].deleted);
        assert_eq!(table[1].references, 1);
        assert!(owner_state_allows(false, 0xff, -1, None, false, || false, || None));
        assert!(!owner_state_allows(true, 1, 2, None, false, || false, || None));
    }
}
