//! その他の行 (行列、登録、残りの所有者処理)。

/// 00409b20: 軸・角度からの回転行列 (行優先 3x3)。
/// sin/cos を先に取り、omcs=1-cs、x2/y2/z2、xym/xzm/yzm をトレース順に計算する。
pub fn r00409b20_rotation(angle: f32, x: f32, y: f32, z: f32) -> [f32; 9] {
    let (sn, cs) = angle.sin_cos();
    let omcs = 1.0 - cs;
    let x2 = x * x;
    let y2 = y * y;
    let z2 = z * z;
    let xym = x * y * omcs;
    let xzm = x * z * omcs;
    let yzm = y * z * omcs;
    let xsn = x * sn;
    let ysn = y * sn;
    let zsn = z * sn;
    [
        x2 * omcs + cs, xym - zsn, xzm + ysn,
        xym + zsn, y2 * omcs + cs, yzm - xsn,
        xzm - ysn, yzm + xsn, z2 * omcs + cs,
    ]
}

/// 00409c40: 元の unk00/unk04/unk08 を自分の unk08/unk0C/unk10 へコピーし、
/// unkE4=true, unkE5=true を立てる。
#[derive(Debug, PartialEq)]
pub struct Copy09c40 { pub unk08: u32, pub unk0c: u32, pub unk10: u32, pub unke4: bool, pub unke5: bool }
pub fn r00409c40_copy(src: [u32; 3]) -> Copy09c40 {
    Copy09c40 { unk08: src[0], unk0c: src[1], unk10: src[2], unke4: true, unke5: true }
}

/// 00402e60 (部分): 文字列キーへの値登録の本体はシーム。
pub fn r00402e60_set(key: &str, value: i32, seam: &mut dyn FnMut(&str, i32)) { seam(key, value); }
/// 00402ef0 (部分): 設定コレクションへの登録本体はシーム。
pub fn r00402ef0_add_setting(seam: &mut dyn FnMut()) { seam(); }
/// 00403080 (部分): グローバル初期化の本体はシーム。
pub fn r00403080_global_init(seam: &mut dyn FnMut()) { seam(); }
/// 00403100: 基底登録 (値と文脈) の後、グローバル初期化シーム→登録シームの順。
pub fn r00403100_register(global_init: &mut dyn FnMut(), register: &mut dyn FnMut()) {
    global_init();
    register();
}

/// 00408bc0: 変換シームの結果があれば、その +0x18 部分の仮想値と
/// +0x38/+0x3c のワード、+0x40 のバイトを自分の 0x1c/0x20/0x24/0x28 へコピーする。
#[derive(Debug, PartialEq)]
pub struct Copy08bc0 { pub f1c: i32, pub f20: i32, pub f24: i32, pub f28: u8 }
pub fn r00408bc0_copy(param: i32, cast: &mut dyn FnMut(i32) -> Option<(i32, i32, i32, u8)>, out: &mut Copy08bc0) {
    if let Some((a, b, c, d)) = cast(param) {
        out.f1c = a; out.f20 = b; out.f24 = c; out.f28 = d;
    }
}

/// 00408ec0 (部分): 所有者に対する基底フォーム解決の本体はシーム。
pub fn r00408ec0_resolve(seam: &mut dyn FnMut()) { seam(); }
/// 00409030 (部分): 受信者への値送出の本体はシーム。
pub fn r00409030_send(seam: &mut dyn FnMut()) { seam(); }

/// 0041e300 (部分): ホルダの後始末本体はシーム。
pub fn r0041e300_cleanup(seam: &mut dyn FnMut()) { seam(); }
/// 0041e540 (部分): 入力からの actor 生成の本体はシーム。
pub fn r0041e540_create_actor(seam: &mut dyn FnMut() -> Option<u32>) -> Option<u32> { seam() }

/// 0041eb50: vtable を差し替え、unk08 があれば解放シームを呼ぶ。
pub fn r0041eb50_destroy(unk08: Option<u32>, free: &mut dyn FnMut(u32)) -> u32 {
    if let Some(v) = unk08 { free(v); }
    0x00db71a8
}

/// 0041ef80: ガードの下で sub の m24=0 にしてから sub を削除する。
pub fn r0041ef80_destroy_sub(has_sub: bool, clear_field: &mut dyn FnMut(), delete: &mut dyn FnMut()) {
    if has_sub { clear_field(); delete(); }
}

/// 0041faa0: add=true: 件数を数え、件数を 1 に設定し、優先度が -FLT_MAX より
/// 大きければ best を項目にする。
/// add=false: 件数を数え、<=1 なら項目を除去して全項目から最大優先度を best にする。
/// >1 なら件数を count-1 に設定する。
pub struct PriorityMap {
    pub counts: Vec<(u32, i32)>,
    pub priorities: Vec<(u32, f32)>,
    pub best: Option<u32>,
}
pub fn r0041faa0_update(map: &mut PriorityMap, item: u32, add: bool) {
    let count = map.counts.iter().find(|(k, _)| *k == item).map(|(_, c)| *c).unwrap_or(0);
    let set_count = |map: &mut PriorityMap, v: i32| {
        if let Some(e) = map.counts.iter_mut().find(|(k, _)| *k == item) { e.1 = v; }
        else { map.counts.push((item, v)); }
    };
    if add {
        set_count(map, 1);
        let p = map.priorities.iter().find(|(k, _)| *k == item).map(|(_, p)| *p).unwrap_or(f32::MIN);
        if p > -f32::MAX { map.best = Some(item); }
    } else if count <= 1 {
        map.counts.retain(|(k, _)| *k != item);
        let mut highest = -f32::MAX;
        for (k, p) in map.priorities.iter() {
            if *p > highest { highest = *p; map.best = Some(*k); }
        }
    } else {
        set_count(map, count - 1);
    }
}
