//! B138 行グループ G（台帳 S015）: 再構築・キャスト・運用系の行群。
//! グループ E から分割（400行上限対応）。

use crate::b138_seams::Events;

// ---- S015:473 — 再構築行: 値とフラグを控え、再構築し、控えを戻し、
// リセット (0.0) を呼ぶ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x473 {
    pub value: i32,
    pub flag: bool,
}
pub fn s015_473_rebuild(obj: &mut S015x473, arg: usize, ext: &mut dyn FnMut(usize), rebuild: &mut dyn FnMut(), reset: &mut dyn FnMut(f32)) {
    ext(arg);
    let saved = obj.value;
    let saved_flag = obj.flag;
    rebuild();
    obj.value = saved;
    obj.flag = saved_flag;
    reset(0.0);
}

// ---- S015:278 — コピー先へ写し、光効果へ変換できればフィールド48を写す行。
pub fn s015_278_copy(
    f48: i32,
    target: usize,
    copy_to: &mut dyn FnMut(usize),
    cast_light: &mut dyn FnMut(usize) -> Option<usize>,
    set_f48: &mut dyn FnMut(usize, i32),
) {
    copy_to(target);
    let light = match cast_light(target) {
        Some(l) => l,
        None => return,
    };
    set_f48(light, f48);
}

// ---- S015:254 — ベース処理の後、引数をキャストして返す行。
pub fn s015_254_cast(actor: usize, base: &mut dyn FnMut(usize), cast: &mut dyn FnMut(usize) -> usize) -> usize {
    base(actor);
    cast(actor)
}

// ---- S015:352 — 入力のフォームIDを解決しキャストして全局へ保持する行。
pub fn s015_352_store(
    global_slot: &mut usize,
    form_id: u32,
    resolve: &mut dyn FnMut(u32) -> usize,
    cast: &mut dyn FnMut(usize) -> usize,
) {
    *global_slot = cast(resolve(form_id));
}

// ---- S015:32 — 引数をキャストし、全局サウンドと 0 でメソッドを呼ぶ行。
pub fn s015_32_call(arg: usize, sound: usize, cast: &mut dyn FnMut(usize) -> usize, method: &mut dyn FnMut(usize, usize, i32)) {
    let obj = cast(arg);
    method(obj, sound, 0);
}

// ---- S015:326 — 取得しバリアを挟み、値があればその中身を返す行。
pub fn s015_326_get(ev: &mut Events, get: &mut dyn FnMut() -> Option<i32>) -> i32 {
    let data = get();
    ev.record0("barrier");
    data.unwrap_or(0)
}

// ---- S015:133 — 全局フラグが無ければ 0、キャッシュが無ければ
// ID 0x164 を解決・キャストして保持し、キャッシュを返す行。
pub fn s015_133_get(
    flag: bool,
    cache: &mut Option<usize>,
    resolve: &mut dyn FnMut(u32) -> usize,
    cast: &mut dyn FnMut(usize) -> usize,
) -> usize {
    if !flag {
        return 0;
    }
    if cache.is_none() {
        *cache = Some(cast(resolve(0x164)));
    }
    cache.unwrap()
}

// ---- S015:330 — キャッシュが無ければマーカーを生成し名前
// "marker_error.nif" を設定・登録して保持し、キャッシュを返す行。
pub fn s015_330_get(
    cache: &mut Option<usize>,
    make: &mut dyn FnMut() -> usize,
    set_name: &mut dyn FnMut(usize, &str),
    register: &mut dyn FnMut(usize),
) -> usize {
    if cache.is_none() {
        let p = make();
        set_name(p, "marker_error.nif");
        *cache = Some(p);
        register(p);
    }
    cache.unwrap()
}

// ---- S015:38 — メディア取得 ("MUSMysteriousStrangerA02", 0x200101) の
// ハンドルへ再生 (0) を呼ぶ行。
pub fn s015_38_play(fetch: &mut dyn FnMut(&str, u32) -> usize, play: &mut dyn FnMut(usize, i32)) {
    let h = fetch("MUSMysteriousStrangerA02", 0x200101);
    play(h, 0);
}

// ---- S015:231 — メディア取得→再生→別名再生の順序行。
pub fn s015_231_play(
    fetch_into: &mut dyn FnMut(&str, u32) -> usize,
    play: &mut dyn FnMut(usize, i32),
    play_named: &mut dyn FnMut(&str, u32),
) {
    let r = fetch_into("MUSMysteriousStrangerA01", 0x210101);
    play(r, 0);
    play_named("MUSMysteriousStrangerA02", 0x20200101);
}

// ---- S015:270 — 原典回収済み switch 行（f3_decomp 原典
// f3blk_006a0000_o2.cpp の同アドレス本体で switch 境界を確認）。
// 効果リストが空でなければ状態5で偽。種別 1/4/10 は各キャスト経路で真。
// それ以外は状態6判定→選択設定→対象設定→効果有無で分岐し真。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x270 {
    pub state08: i32,
}
pub fn s015_270_cast(
    obj: &mut S015x270,
    effects_empty: bool,
    spell_type: i32,
    has_target: bool,
    effects_has: bool,
    unk34: &mut dyn FnMut() -> bool,
    ev: &mut Events,
) -> bool {
    if effects_empty {
        obj.state08 = 5;
        return false;
    }
    match spell_type {
        1 => {
            ev.record0("cast10");
            return true;
        }
        4 => {
            ev.record0("cast00");
            return true;
        }
        10 => {
            ev.record0("cast04");
            return true;
        }
        _ => {}
    }
    if unk34() {
        obj.state08 = 6;
        return false;
    }
    ev.record0("set_selected");
    ev.record0("set_target");
    if effects_has && has_target {
        ev.record0("unk1c");
    } else {
        ev.record0("unk20");
    }
    true
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cast270_recovered_switch() {
        // 原典回収で確定: 種別 1 は cast10 経路で真、状態は変えない。
        let mut o = S015x270::default();
        let mut ev = Events::new();
        assert!(s015_270_cast(&mut o, false, 1, true, false, &mut || false, &mut ev));
        assert_eq!(ev.0, vec!["cast10"]);
        // 効果が空なら状態 5 で偽。
        let mut ev = Events::new();
        assert!(!s015_270_cast(&mut o, true, 1, true, false, &mut || false, &mut ev));
        assert_eq!(o.state08, 5);
        // その他の種別は選択設定まで進み真。
        let mut ev = Events::new();
        assert!(s015_270_cast(&mut o, false, 3, true, true, &mut || false, &mut ev));
        assert_eq!(ev.0, vec!["set_selected", "set_target", "unk1c"]);
    }

    #[test]
    fn get330_names_marker() {
        // トレース: 名前は "marker_error.nif"。
        let mut cache = None;
        let mut names = Vec::new();
        let p = s015_330_get(&mut cache, &mut || 42, &mut |_, n| names.push(n.to_string()), &mut |_| {});
        assert_eq!(p, 42);
        assert_eq!(names, vec!["marker_error.nif"]);
    }
}
