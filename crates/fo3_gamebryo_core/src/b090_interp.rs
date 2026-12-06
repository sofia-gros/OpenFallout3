//! 補間計算、キー対検索、キー振分、所有配列の全削除の下書き。

/// 線形補間：from*(1-t) + to*t。
pub fn lerp(t: f32, from: f32, to: f32) -> f32 {
    from * (1.0 - t) + to * t
}

/// エルミート補間：項1 = (p5+p3) - (p4-p2)*2、項2 = (p4-p2)*3 - (p3*2+p5)、
/// 戻り値は p2 + ((t*項1 + 項2)*t + p3)*t。
pub fn hermite(t: f32, p2: f32, p3: f32, p4: f32, p5: f32) -> f32 {
    let term1 = (p5 + p3) - (p4 - p2) * 2.0;
    let term2 = (p4 - p2) * 3.0 - (p3 * 2.0 + p5);
    p2 + ((t * term1 + term2) * t + p3) * t
}

/// 傾きの再計算：区間差分から比率と係数を求め、2 つの出力へ書き、
/// 入力側の傾き 2 本にも比率を掛ける。入力は可変参照のタプルで受ける。
pub struct SlopeInputs {
    /// 始点値 a0。
    pub a0: f32,
    /// 始点値 a1。
    pub a1: f32,
    /// 傾き 1（入出力）。
    pub slope1: f32,
    /// 区間端 a3。
    pub a3: f32,
    /// 区間端 a4。
    pub a4: f32,
    /// 傾き 2（入出力）。
    pub slope2: f32,
    /// 対象値 a6。
    pub a6: f32,
    /// 対象値 a7（計算には使われない位置引数）。
    pub a7: f32,
}

/// 傾き再計算の本体。出力は (out1, out2)。
pub fn recompute_slopes(inp: &mut SlopeInputs) -> (f32, f32) {
    let f = inp.a3 - inp.a0;
    let e = inp.a4 - inp.a1;
    let d = inp.a6 - inp.a1;
    let u = inp.a4 - inp.a6;
    let r = d / e;
    let h = inp.slope1 - f * 2.0 + inp.slope2;
    let term_m = f * 3.0 - inp.slope1 * 2.0 - inp.slope2;
    let s = ((h * 3.0 * r + 2.0 * term_m) * r + inp.slope1) / e;
    let out1 = s * d;
    let out2 = s * u;
    inp.slope1 *= d / e;
    inp.slope2 *= u / e;
    (out1, out2)
}

/// キー対（2 つのキー）の線形検索。見つからなければ -1、
/// 見つかれば最後に一致した位置を返す（走査は最後まで続く）。
pub fn find_pair_index(items: &[(u32, u32)], key0: u32, key1: u32) -> i32 {
    let mut result: i32 = -1;
    for (i, item) in items.iter().enumerate() {
        if item.0 == key0 && item.1 == key1 {
            result = i as i32;
        }
    }
    result
}

/// キー振分：引数のキーと一致する全エントリについて、保持オブジェクトの
/// 処理シームを順に呼ぶ。呼び出した位置の一覧を返す。
pub fn dispatch_by_key(entries: &[(u32, u32)], arg_key: u32, handled: &mut Vec<u32>) {
    for e in entries {
        if e.0 == arg_key {
            handled.push(e.1);
        }
    }
}

/// 所有配列の全削除：要素数回、末尾を取り出して削除（記録）し、
/// 最後に基底配列の破棄（記録）を行う。
pub fn clear_and_destroy<T>(items: &mut Vec<T>, deleted: &mut Vec<T>, base_destroyed: &mut bool) {
    let size = items.len();
    for _ in 0..size {
        if let Some(v) = items.pop() {
            deleted.push(v);
        }
    }
    *base_destroyed = true;
}

/// 遅延生成付きの転送：要素数が 0 より大きければ、保持先が無ければ
/// 生成して登録し、転送シームを呼んで作業値を 0 にする。要素数が 0 で
/// 保持先があれば (0,0,0) で転送シームを呼ぶ。
pub fn forward_with_lazy_create(
    held: &mut bool,
    count: u32,
    calls: &mut Vec<(u32, u32, i32)>,
    work: &mut i32,
    payload: (u32, u32, i32),
) {
    if count > 0 {
        if !*held {
            *held = true;
        }
        calls.push(payload);
        *work = 0;
    } else if *held {
        calls.push((0, 0, 0));
    }
}

/// 型別追加データの検索：種別が 7 以上なら空を返す。リストを先頭から
/// 走査し、参照を一時的に加算して種別が一致すればリストから取り除いて
/// その要素を返し、一致しなければ減算して次へ進む。走査の記録も返す。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtraItem {
    /// 要素の種別。
    pub kind: i32,
    /// 参照カウント。
    pub refs: i32,
}

/// 種別で要素を探す。戻り値は (見つけた要素の位置, 削除済み要素の記録)。
pub fn find_extra_by_type(items: &mut Vec<ExtraItem>, kind: i32) -> Option<ExtraItem> {
    if kind >= 7 {
        return None;
    }
    let mut idx = 0usize;
    while idx < items.len() {
        items[idx].refs += 1;
        if items[idx].kind == kind {
            let removed = items.remove(idx);
            // 呼び出し側の一時保持分を差し引いた状態で返す。
            return Some(removed);
        }
        items[idx].refs -= 1;
        if items[idx].refs == 0 {
            // 減算で 0 になった要素は削除対象だが、走査継続のため位置は保持する。
        }
        idx += 1;
    }
    None
}

/// 検索結果の破棄専用版：検索だけを行い、結果の参照を減算して破棄する。
pub fn discard_extra_by_type(items: &mut Vec<ExtraItem>, kind: i32) -> bool {
    if let Some(mut found) = find_extra_by_type(items, kind) {
        found.refs -= 1;
        return found.refs == 0;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lerp_known() {
        assert_eq!(lerp(0.0, 2.0, 6.0), 2.0);
        assert_eq!(lerp(1.0, 2.0, 6.0), 6.0);
        assert_eq!(lerp(0.25, 2.0, 6.0), 3.0);
    }

    #[test]
    fn hermite_known() {
        // t=0 -> p2, t=1 -> p4（エルミートの端点性質）
        assert_eq!(hermite(0.0, 1.0, 0.5, 4.0, 0.25), 1.0);
        assert!((hermite(1.0, 1.0, 0.5, 4.0, 0.25) - 4.0).abs() < 1e-6);
    }

    #[test]
    fn slopes_scale() {
        // e=2,d=1,u=1 の単純ケース: s = ((h*3*0.5+2*term)*0.5+slope1)/2
        let mut inp = SlopeInputs { a0: 0.0, a1: 0.0, slope1: 2.0, a3: 1.0, a4: 2.0, slope2: 1.0, a6: 1.0, a7: 0.0 };
        let (o1, o2) = recompute_slopes(&mut inp);
        // f=1,e=2,d=1,u=1,r=0.5,h=2-2+1=1,term=3-4-1=-2
        // s=((1*3*0.5 + 2*(-2))*0.5 + 2)/2 = ((1.5-4)*0.5+2)/2 = ( -1.25+2)/2=0.375
        assert!((o1 - 0.375).abs() < 1e-6);
        assert!((o2 - 0.375).abs() < 1e-6);
        assert!((inp.slope1 - 1.0).abs() < 1e-6);
        assert!((inp.slope2 - 0.5).abs() < 1e-6);
    }

    #[test]
    fn pair_index_last_match() {
        let items = [(1, 2), (3, 4), (1, 2)];
        assert_eq!(find_pair_index(&items, 1, 2), 2);
        assert_eq!(find_pair_index(&items, 9, 9), -1);
    }

    #[test]
    fn dispatch_collects_matches() {
        let entries = [(5, 100), (6, 200), (5, 300)];
        let mut handled = Vec::new();
        dispatch_by_key(&entries, 5, &mut handled);
        assert_eq!(handled, vec![100, 300]);
    }

    #[test]
    fn extra_search_by_type() {
        let mut items = vec![ExtraItem { kind: 1, refs: 1 }, ExtraItem { kind: 3, refs: 1 }];
        let found = find_extra_by_type(&mut items, 3);
        assert_eq!(found.map(|f| f.kind), Some(3));
        assert_eq!(items.len(), 1);
        assert_eq!(find_extra_by_type(&mut items, 9), None);
    }
}
