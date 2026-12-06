//! 参照・生成・その他シーム主体の関数群。
use crate::b097_vec4::V4;

/// VA 009e0d90: 所有者比較の制御骨格。仮想呼び出し群はシーム。
pub struct Seam0d90 {
    pub v38_self: i32,
    pub v38_other: i32,
}

/// VA 009e0d90 本体: owner/other が両方あり v38 が異なる場合のみ付け替え手順を実行する。
pub fn f009e0d90(
    has_owner: bool,
    has_other: bool,
    seam: &Seam0d90,
    log: &mut Vec<&'static str>,
) -> bool {
    let mut r = false;
    if has_owner {
        if has_other {
            if seam.v38_self != seam.v38_other {
                log.push("v40");
                log.push("v53(other,1)");
                log.push("attach(owner)");
                r = true;
            }
        } else {
            log.push("v40");
        }
    }
    r
}

/// VA 009e0e20: entry→sub が存在すれば照会結果を返し、後処理シームを呼ぶ。
pub fn f009e0e20(has_sub: bool, query_result: bool, log: &mut Vec<&'static str>) -> bool {
    let mut result = false;
    if has_sub {
        result = query_result;
        log.push("v53(sub,0)");
    }
    result
}

/// VA 009e1260: arg 先行オフセット -4 のソースを走査する骨格。生成・各呼び出しはシーム（呼び出し順序のみ再現）。
pub fn f009e1260(count: i32, log: &mut Vec<String>) {
    log.push("new_holder".to_string());
    for i in 0..count {
        log.push(format!("add_item[{i}]"));
    }
    log.push("vf35".to_string());
    log.push("remove_reference".to_string());
    log.push("vf47".to_string());
}

/// VA 009e1ae0 (FWD-CALL1): +0x10 オフセット、要素数 50 で転送する呼び出しの引数束。
pub fn f009e1ae0_args() -> (i32, i32) {
    (0x10, 50)
}

/// VA 009e1e30: ソースからのコピー初期化。AddRef の条件（memory ありで refs 増）はソース側シーム。
#[derive(Clone, Copy, Debug)]
pub struct Owner1e30 {
    pub refs: i32,
    pub flags: i32,
    pub v: V4,
    pub first: i32,
    pub second: i32,
}

/// VA 009e1e30 本体。
pub fn f009e1e30(src_v: V4, first: i32, second: i32) -> Owner1e30 {
    Owner1e30 { refs: 1, flags: 0, v: src_v, first, second }
}

/// VA 009f22d0 (HELD): 自明な 1 フィールド代入のみの本体。
/// 保留印だが本体が自明な setter のため、先行レーンの自明 getter 例に倣い下書きに含める（理由は STATUS 記載）。
pub fn f009f22d0(unk61: &mut u8, value: u8) {
    *unk61 = value;
}

/// VA 009ef440: 生成呼び出しの引数束 (a, 1)。
pub fn f009ef440_args(a: i32) -> (i32, i32) {
    (a, 1)
}

/// VA 009ef7a0: 初期化呼び出し順序の記録骨格（テーブル値はシーム）。
pub fn f009ef7a0(value: i32, member_arg: i32, log: &mut Vec<String>) {
    log.push(format!("init({value})"));
    log.push(format!("member_init({member_arg:#x})"));
}

/// VA 009f32b0: 確保サイズ 21（識別子レコード）＋2 つの初期化呼び出しの骨格。
pub fn f009f32b0_args() -> (i32, i32) {
    (0, 21)
}

/// VA 009f3bd0: タグ判定部分。tag==3 はマスク除去、tag 1/2 は false、tag 0 は処理継続。
pub fn f009f3bd0_tag(tagged: u64) -> Option<u64> {
    let tag = tagged & 3;
    if tag == 3 {
        Some(tagged & !3u64)
    } else if tag != 0 {
        None
    } else {
        Some(tagged)
    }
}

/// VA 009f3bd0: ノード種別 1 かつ motion != 7 のときのみ生成条件が成立する部分。
pub fn f009f3bd0_should_spawn(node_type: i32, has_entity: bool, motion: i32, same_world: bool) -> bool {
    node_type == 1 && has_entity && motion != 7 && same_world
}

/// ばね生成パラメータ（009f3bd0 の固定値）。
pub fn f009f3bd0_spring_params() -> (f32, f32, f32) {
    (0.5, 0.3, 0.95)
}

/// VA 009edb90: 保持先への転送（シーム）。
pub fn f009edb90(log: &mut Vec<&'static str>) {
    log.push("target_run");
}

/// VA 009ecee0: 保持先の仮想呼び出し結果をそのまま返す（シーム値）。
pub fn f009ecee0(seam_value: i32) -> i32 {
    seam_value
}

/// VA 009eceb0: ベクトルをコピーし w を差し替える。
pub fn f009eceb0(p: V4, f: f32) -> V4 {
    let mut v = p;
    v.w = f;
    v
}
