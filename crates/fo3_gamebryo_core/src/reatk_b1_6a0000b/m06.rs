//! 50–99行帯その6: 構築・複製・参照カウント。

/// 0x006b4860: 基底処理の後、object があれば query 結果の context を、
/// 無ければ fallback を context とする。elapsed/state を保存してリセットし、
/// 復元して update(0.0) を呼ぶ。context を返す。
pub fn init_effect_context(
    has_object: bool, query_context: i32, fallback: i32, mut ev: impl FnMut(&str),
) -> i32 {
    ev("base");
    let context = if has_object {
        ev("query");
        query_context
    } else {
        fallback
    };
    ev("reset");
    ev("update:0");
    context
}

/// 0x006b97f0: グローバル確保を行い、成功すれば構築して結果を返す。
/// 確保できなければ None。ガードは構築成功時に解放される（delete されない）。
pub fn alloc_construct_global(alloc_ok: bool, mut ev: impl FnMut(&str)) -> Option<i32> {
    ev("alloc");
    if alloc_ok {
        ev("ctor");
        return Some(7);
    }
    None
}

/// 0x006b9e30: 0x50 バイトを確保し、成功すれば構築する。
/// 最後に必ず notify(result) を呼ぶ。結果を返す。
pub fn alloc_and_notify(alloc_ok: bool, mut ev: impl FnMut(&str)) -> Option<i32> {
    ev("alloc:80");
    let result = if alloc_ok {
        ev("ctor");
        Some(7)
    } else {
        None
    };
    match result {
        Some(v) => ev(&format!("notify:{}", v)),
        None => ev("notify:none"),
    }
    result
}

/// 0x006baa20: 基底構築の後、フィールドを初期化（unk54=0、テーブル差替、
/// formId=0、unk50=0、両ベクトルをゼロ、unk70/unk71=0）して自身を返す。
pub fn construct_bound_object(mut ev: impl FnMut(&str)) {
    ev("base");
    ev("init");
}

/// 0x006baab0: (unk28, node, unk0C) で複製を構築し基底コピーを行い、
/// フィールド群を写す。unk71 が真で複製側が未設定で node があれば通知する。
/// 最後に unk71 を写す。複製側の unk71 を返す。
pub fn clone_object_fields(
    unk71: bool, dst_unk71: bool, has_node: bool, mut ev: impl FnMut(&str),
) -> bool {
    ev("ctor");
    ev("copy");
    if unk71 && !dst_unk71 && has_node {
        ev("notify");
    }
    ev("set71");
    unk71
}

/// 0x006a4280: 複製を構築して基底コピーを行い、本体参照と20件の参照を
/// （あるものだけ）深く複製する。本体参照があり unka6 が真で武器のモデルが
/// あれば登録する。unka7 が真なら各参照の二足モデルを登録する。
/// 最後に unka4 を写す。
pub fn clone_with_refs(
    has_main_ref: bool, refs: &[bool], unka6: bool, weapon_ok: bool, unka7: bool,
    mut ev: impl FnMut(&str),
) {
    ev("ctor");
    ev("copy");
    if has_main_ref {
        ev("ref:main");
    }
    for (i, r) in refs.iter().enumerate() {
        if *r {
            ev(&format!("ref:{}", i));
        }
    }
    if has_main_ref && unka6 && weapon_ok {
        ev("weap");
    }
    if unka7 {
        for (i, r) in refs.iter().enumerate() {
            if *r {
                ev(&format!("biped:{}", i));
            }
        }
    }
    ev("tail");
}

/// 0x006a03d0 の構築結果。
pub struct BucketMapInit {
    pub count: u32,
    pub bucket_bytes: u32,
    pub entries_zeroed: usize,
    pub head: u32,
}

/// 0x006a03d0: バケットマップを初期化する（count=0x25、buckets は 0x94 バイトで
/// ゼロ埋め、テーブル差替）。本体は unk0000=1 とし、64エントリの値を
/// do-while（残り63から数え64回）で 0 にする。
pub fn construct_bucket_map() -> BucketMapInit {
    let mut zeroed = 0usize;
    let mut remaining: i32 = 63;
    loop {
        zeroed += 1;
        remaining -= 1;
        if remaining < 0 {
            break;
        }
    }
    BucketMapInit { count: 0x25, bucket_bytes: 0x94, entries_zeroed: zeroed, head: 1 }
}

/// 0x006b0580: item または info が無ければ false。info の id が自分の id と
/// 異なれば true（挿入しない）。リストに (key, value) の重複があれば false。
/// 無ければ先頭へ挿入して true。
pub fn insert_unique(
    has_item: bool, has_info: bool, self_id: i32, info_id: i32, key: i32, value: i32,
    existing: &[(i32, i32)],
) -> bool {
    if !has_item || !has_info {
        return false;
    }
    if info_id != self_id {
        return true;
    }
    for node in existing {
        if node.0 == key && node.1 == value {
            return false;
        }
    }
    true
}

/// 0x006a8b30: 基底処理の後、provider があれば object を取得し、
/// object があればそのフィールドを処理する。
pub fn refresh_effect(has_provider: bool, has_object: bool, mut ev: impl FnMut(&str)) {
    ev("base");
    if has_provider && has_object {
        ev("process");
    }
}

/// 0x006a8f30: 参照が異なる場合だけ、旧参照を減算し、代入し、新参照を加算する。
pub fn set_ref_counted(
    current: &mut Option<i32>, new: Option<i32>, mut ev: impl FnMut(&str),
) {
    if *current != new {
        if let Some(old) = *current {
            ev(&format!("dec:{}", old));
        }
        *current = new;
        if let Some(n) = *current {
            ev(&format!("inc:{}", n));
        }
    }
}

/// 0x006b23e0: enabled のときだけ動作する。参照が異なれば旧参照を減算し
/// （結果が 0 なら破棄）、代入し、新参照を加算する。
/// 最後に必ず update(payload, 1) を呼ぶ。
pub fn set_target_ref(
    current: &mut Option<i32>, new: Option<i32>, enabled: bool, dec_to_zero: bool,
    mut ev: impl FnMut(&str),
) {
    if enabled {
        if *current != new {
            if let Some(old) = *current {
                ev(&format!("dec:{}", old));
                if dec_to_zero {
                    ev("destroy");
                }
            }
            ev("assign");
            *current = new;
            if let Some(n) = *current {
                ev(&format!("inc:{}", n));
            }
        }
        ev("update");
    }
}
