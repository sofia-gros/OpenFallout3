//! アニメーション／ラグドール系（台帳 G023 トレース準拠、重い callee は seam）。
use crate::b095_common::*;

/// VA 008c5450: コントローラのストリームリンク。base link seam の後、
/// ファイルバージョン < 0x0A010068 のときだけ補間オブジェクトを作って Collapse seam を呼ぶ。
/// 呼び出し順序は log に "base","make","collapse" として残る。
pub fn f_008c5450(file_version: u32, log: &mut Vec<&'static str>) {
    log.push("base");
    if file_version < 0x0A010068 {
        log.push("make");
        log.push("collapse");
    }
}

/// VA 008c1c80 の判定部: バージョンが 0x4010003 以上、または index が範囲外なら None 相当。
pub fn f_008c1c80_reject(version: u32, index: u32, count: u32) -> bool {
    version >= 0x4010003 || index >= count
}

/// VA 008c1ed0 の分岐部: 旧バージョンなら変換経路、そうでなければ通常経路。
/// 範囲外なら result を 0 にして終了するラベルを返す。
pub fn f_008c1ed0_route(version: u32, index: u32, count: u32) -> &'static str {
    if version < 0x04010003 {
        "legacy"
    } else if index >= count {
        "zero_result"
    } else {
        "direct"
    }
}

/// Apply 系の共通サンプリング: provider から index, index+1, index+2 を読む（VA 008c8cd0）。
pub fn f_008c8cd0_sample(provider: &dyn Fn(u32) -> f32, index: u32) -> V4 {
    V4::new(provider(index), provider(index + 1), provider(index + 2), 0.0)
}

/// VA 008dc750 / 008dc830 共通の転送: 浮動小数フィールドの交差複写と
/// 符号なしフィールドの 0.25 倍（float 経由、符号なしへ変換）。
pub struct PoseRecord {
    pub at0c: f32,
    pub at10: f32,
    pub at18: f32,
    pub at38: u32,
    pub at3c: u32,
}
pub struct PoseOut {
    pub at0c: f32,
    pub at10: f32,
    pub at1c: f32,
    pub at29c: u32,
    pub at298: u32,
}

/// VA 008dc750 本体。
pub fn f_008dc750(rec: &PoseRecord, out: &mut PoseOut) {
    out.at0c = rec.at10 * 0.3;
    out.at10 = rec.at0c * 0.1;
    out.at1c = rec.at18 * 0.0;
    out.at29c = (rec.at38 as f32 * 0.25) as u32;
    out.at298 = (rec.at3c as f32 * 0.25) as u32;
}

/// VA 008dc830 の符号なし部: (unsigned)((float)value * 0.25) を second, first の順に計算。
pub fn f_008dc830_unsigned(value38: u32, value3c: u32) -> (u32, u32) {
    let second = (value38 as f32 * 0.25) as u32;
    let first = (value3c as f32 * 0.25) as u32;
    (second, first)
}

/// VA 008dc690: グループ妥当性。種別 13/12 は無効、2 は attached 必須、
/// 7 は 3 つのサブ述語が全て真であることが必須。戻り値は valid && group あり を 1/0 で。
pub struct GroupItem {
    pub kind: i32,
    pub attached: bool,
    pub sub: [bool; 3],
}
pub fn f_008dc690(has_group: bool, items: &[GroupItem]) -> i32 {
    let mut valid = true;
    if has_group {
        for it in items {
            if !valid {
                break;
            }
            if it.kind == 13 || it.kind == 12 {
                valid = false;
            } else {
                match it.kind {
                    2 => {
                        if !it.attached {
                            valid = false;
                        }
                    }
                    7 => {
                        if !it.sub[0] || !it.sub[1] || !it.sub[2] {
                            valid = false;
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    if valid && has_group { 1 } else { 0 }
}

/// VA 008dca30 / 008dcae0 共通: 1 始まりインデックス表を走査し、
/// 種別 13 は解決 seam で置換、種別 2 / 7 を activate フラグ付きで呼ぶ。
/// activate=true が 008dca30、false が 008dcae0。種別 2 では unkac=0 の副作用も返す。
pub struct TableItem {
    pub kind: i32,
    pub resolved: Option<usize>,
}
pub fn f_008dca30_activate(indices: &[i32], items: &[Option<TableItem>], activate: bool, log: &mut Vec<(usize, i32, bool)>) -> Vec<usize> {
    let mut zeroed = vec![];
    for &raw in indices {
        let index = raw - 1;
        if index < 0 {
            continue;
        }
        let Some(Some(item)) = items.get(index as usize) else { continue };
        let mut kind = item.kind;
        let mut target = index as usize;
        if kind == 13 {
            match item.resolved {
                Some(r) => {
                    target = r;
                    kind = items.get(r).and_then(|o| o.as_ref()).map(|i| i.kind).unwrap_or(0);
                }
        None => continue,
            }
        }
        match kind {
            2 => {
                log.push((target, 2, activate));
                if activate {
                    zeroed.push(target);
                }
            }
            7 => {
                log.push((target, 7, activate));
            }
            _ => {}
        }
    }
    zeroed
}

/// VA 008dc980: 要素集合のトグル。先頭要素の状態が enable と一致すれば何もしない。
/// enable なら状態なし要素を追加 seam へ、無効化なら状態あり要素を挿入 seam へ。
pub fn f_008dc980(states: &[bool], enable: bool, has_ref_object: bool, add: &mut dyn FnMut(usize), insert: &mut dyn FnMut(usize)) {
    if states.is_empty() {
        return;
    }
    let state = states[0];
    if !has_ref_object {
        return;
    }
    if enable {
        if state {
            return;
        }
    } else if !state {
        return;
    }
    if enable {
        for (i, s) in states.iter().enumerate() {
            if !s {
                add(i);
            }
        }
    } else {
        for (i, s) in states.iter().enumerate() {
            if *s {
                insert(i);
            }
        }
    }
}

/// VA 008dd320: 状態バイト遷移。f41 が 0 の間は rel の refresh seam を呼び、
/// f42 を f41 へ複写、f220 を真理値化して f222 へ（立ち下がりで f223=1）、
/// f21d を真理値化して f21e へ、f28e==0 かつ複写値が非零なら Update(false) seam。
#[derive(Clone, Copy, Debug, Default)]
pub struct TransState {
    pub f41: u8,
    pub f42: u8,
    pub f220: u8,
    pub f222: u8,
    pub f223: u8,
    pub f21d: u8,
    pub f21e: u8,
    pub f28e: u8,
    pub f43: u8,
    pub has_rel: bool,
}
pub fn f_008dd320(s: &mut TransState, refresh_rel: &mut dyn FnMut(), update_false: &mut dyn FnMut()) {
    if s.f41 == 0 && s.has_rel {
        refresh_rel();
    }
    let prev = s.f222;
    let copied = s.f42;
    s.f41 = copied;
    let wide = s.f220 != 0;
    s.f43 = 0;
    s.f222 = wide as u8;
    if prev != 0 && !wide {
        s.f223 = 1;
    }
    let other = s.f21d != 0;
    s.f21e = other as u8;
    s.f21e = other as u8;
    if s.f28e == 0 && copied != 0 {
        update_false();
    }
}

/// VA 008dfac0: エントリ状態問い合わせ。3 つの索引ノードのいずれかが存在し
/// フラグビット1 が落ちていれば true。
pub fn f_008dfac0(entries: &[(Option<u32>, Option<u32>, Option<u32>)]) -> bool {
    let mut res = false;
    for (n3, n2, n1) in entries {
        if res {
            break;
        }
        let bit1 = |f: u32| (f >> 1) & 1 == 1;
        res = (n3.map(|f| !bit1(f)).unwrap_or(false))
            || (n2.map(|f| !bit1(f)).unwrap_or(false))
            || (n1.map(|f| !bit1(f)).unwrap_or(false));
    }
    res
}

/// VA 008dccb0 のレコード処理部: 四元数を正規化し、平行移動に定数 seam と
/// 1/world_f98 を掛ける。quat は (x, y, z, w) 順、戻り値は正規化後の四元数と平行移動。
pub fn f_008dccb0_record(q_in: [f32; 4], t_in: [f32; 3], trans_const: f32, world_f98: f32) -> ([f32; 4], [f32; 3]) {
    let inv_scale = 1.0 / world_f98;
    let mut q = q_in;
    let inv_len = 1.0 / (q[3] * q[3] + q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt();
    q[3] *= inv_len;
    q[0] *= inv_len;
    q[1] *= inv_len;
    q[2] *= inv_len;
    let mut t = [t_in[0] * trans_const, t_in[1] * trans_const, t_in[2] * trans_const];
    t[0] *= inv_scale;
    t[1] *= inv_scale;
    t[2] *= inv_scale;
    (q, t)
}

/// VA 008dce20: 一括ポーズ適用。リスト要素の局所平行移動/回転をノードへ書き (seam 記録)、
/// root 更新 seam、mode != 6 なら配送 seam、flag なら後処理 seam を呼ぶ順序を守る。
pub fn f_008dce20(list_len: usize, mode: i32, flag: bool, log: &mut Vec<String>) {
    for i in 0..list_len {
        log.push(format!("write:{i}"));
    }
    log.push("root_update".to_string());
    if mode != 6 {
        log.push("dispatch".to_string());
    }
    if flag {
        log.push("post".to_string());
    }
}

/// VA 008dc5e0 の縮尺部: 変換済み値に 6.999040126800537 を掛ける。
pub fn f_008dc5e0_scale(v: [f64; 3]) -> [f64; 3] {
    let scale: f64 = 6.999040126800537;
    [v[0] * scale, v[1] * scale, v[2] * scale]
}

/// VA 008dbec0 の重みイージング部: target は fading でなければ 1、そうでなければ 0。
/// nb = (target - b) * rate + b。nb < 0.01 かつ fading なら非活性化。
pub fn f_008dbec0_weight(b: f32, fading: bool, rate: f32) -> (f32, bool) {
    let target: f32 = if !fading { 1.0 } else { 0.0 };
    let nb = (target - b) * rate + b;
    if nb < 0.01 && fading {
        return (0.0, false);
    }
    (nb, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stream_link_version() {
        let mut order = vec![];
        f_008c5450(0x0A010067, &mut order);
        assert_eq!(order, vec!["base", "make", "collapse"]);
        let mut order2 = vec![];
        f_008c5450(0x0A010068, &mut order2);
        assert_eq!(order2, vec!["base"]);
    }
    #[test]
    fn legacy_routes() {
        assert!(f_008c1c80_reject(0x4010003, 0, 10));
        assert!(f_008c1c80_reject(0, 10, 10));
        assert!(!f_008c1c80_reject(0, 3, 10));
        assert_eq!(f_008c1ed0_route(0x04010002, 0, 0), "legacy");
        assert_eq!(f_008c1ed0_route(0x04010003, 5, 5), "zero_result");
        assert_eq!(f_008c1ed0_route(0x04010003, 1, 5), "direct");
    }
    #[test]
    fn pose_transfer() {
        let rec = PoseRecord { at0c: 10.0, at10: 20.0, at18: 7.0, at38: 41, at3c: 9 };
        let mut out = PoseOut { at0c: 0.0, at10: 0.0, at1c: 0.0, at29c: 0, at298: 0 };
        f_008dc750(&rec, &mut out);
        assert_eq!(out.at0c, 6.0);
        assert_eq!(out.at10, 1.0);
        assert_eq!(out.at1c, 0.0);
        assert_eq!(out.at29c, 10);
        assert_eq!(out.at298, 2);
        assert_eq!(f_008dc830_unsigned(41, 9), (10, 2));
    }
    #[test]
    fn group_validity() {
        assert_eq!(f_008dc690(true, &[GroupItem { kind: 1, attached: false, sub: [false; 3] }]), 1);
        assert_eq!(f_008dc690(true, &[GroupItem { kind: 13, attached: false, sub: [false; 3] }]), 0);
        assert_eq!(f_008dc690(true, &[GroupItem { kind: 2, attached: false, sub: [false; 3] }]), 0);
        assert_eq!(f_008dc690(true, &[GroupItem { kind: 7, attached: false, sub: [true, true, false] }]), 0);
        assert_eq!(f_008dc690(true, &[GroupItem { kind: 7, attached: false, sub: [true; 3] }]), 1);
        assert_eq!(f_008dc690(false, &[]), 0);
    }
    #[test]
    fn table_activation() {
        let items = vec![Some(TableItem { kind: 2, resolved: None }), Some(TableItem { kind: 7, resolved: None })];
        let mut log = vec![];
        let zeroed = f_008dca30_activate(&[1, 2, 0, 9], &items, true, &mut log);
        assert_eq!(log, vec![(0, 2, true), (1, 7, true)]);
        assert_eq!(zeroed, vec![0]);
        let mut log2 = vec![];
        let z2 = f_008dca30_activate(&[1], &items, false, &mut log2);
        assert_eq!(log2, vec![(0, 2, false)]);
        assert!(z2.is_empty());
    }
    #[test]
    fn toggle_set() {
        let mut added = vec![];
        let mut inserted = vec![];
        f_008dc980(&[false, true, false], true, true, &mut |i| added.push(i), &mut |i| inserted.push(i));
        assert_eq!(added, vec![0, 2]);
        let mut added2 = vec![];
        f_008dc980(&[true, false], true, true, &mut |i| added2.push(i), &mut |_| {});
        assert!(added2.is_empty());
        let mut ins2 = vec![];
        f_008dc980(&[true, false], false, true, &mut |_| {}, &mut |i| ins2.push(i));
        assert_eq!(ins2, vec![0]);
    }
    #[test]
    fn trans_state() {
        let mut s = TransState { f42: 3, f220: 5, f222: 1, f21d: 2, has_rel: true, ..Default::default() };
        let mut refreshed = 0;
        let mut updated = 0;
        f_008dd320(&mut s, &mut || refreshed += 1, &mut || updated += 1);
        assert_eq!(refreshed, 1);
        assert_eq!(s.f41, 3);
        assert_eq!(s.f222, 1);
        assert_eq!(s.f21e, 1);
        assert_eq!(updated, 1);
        let mut s2 = TransState { f41: 1, f222: 1, f220: 0, ..Default::default() };
        f_008dd320(&mut s2, &mut || refreshed += 1, &mut || {});
        assert_eq!(s2.f223, 1);
    }
    #[test]
    fn entry_query_and_pose() {
        assert!(f_008dfac0(&[(Some(0), None, None)]));
        assert!(!f_008dfac0(&[(Some(2), Some(2), Some(2))]));
        assert!(!f_008dfac0(&[]));
        let (q, t) = f_008dccb0_record([0.0, 0.0, 0.0, 2.0], [1.0, 2.0, 3.0], 2.0, 4.0);
        assert_eq!(q, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(t, [0.5, 1.0, 1.5]);
        let mut log = vec![];
        f_008dce20(2, 6, true, &mut log);
        assert_eq!(log, vec!["write:0", "write:1", "root_update", "post"]);
    }
    #[test]
    fn blend_weight() {
        let (nb, active) = f_008dbec0_weight(0.0, false, 0.5);
        assert_eq!(nb, 0.5);
        assert!(active);
        let (nb2, active2) = f_008dbec0_weight(0.005, true, 0.5);
        assert_eq!(nb2, 0.0);
        assert!(!active2);
    }
}

/// VA 008dcae0: 008dca30 の無効化版（activate=false）。
pub fn f_008dcae0(indices: &[i32], items: &[Option<TableItem>], log: &mut Vec<(usize, i32, bool)>) {
    let _ = f_008dca30_activate(indices, items, false, log);
}
