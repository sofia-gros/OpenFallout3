//! 残りの小規模な下書き群 (台帳 G025 行 221, 237, 303, 316)。
//! 根拠は各行のトレース。未モデル化処理はシームに分離する。

/// VA 00912820 の層番号要素: エントリの obj があれば
/// (obj->unk0C >> 6) & 0x1f、無ければ 0。
pub fn va_00912820_layer(obj_unk0c: Option<u32>) -> u32 {
    match obj_unk0c {
        Some(v) => (v >> 6) & 0x1f,
        None => 0,
    }
}

/// VA 00912820 の走査要素: count は (this と unk08 があれば
/// unk08->unkA0、無ければ 0)。各エントリについて obj が無ければ
/// 跳ばし、種別が一致しなければ跳ばし、一致すれば生成・設定・
/// 適用のシーム列を呼ぶ。追加データ (種別 2) があれば層番号を
/// 計算して位置シームで書き込み、カウントを増やす。
/// 戻り値は処理したエントリ数。
pub fn va_00912820_build(
    entries: &[Option<(bool, Option<u32>)>],
    build: impl Fn(usize),
    apply_extra: impl Fn(u32),
) -> usize {
    let mut done = 0;
    for (i, e) in entries.iter().enumerate() {
        let (is_kind, unk0c) = match e {
            None => continue,
            Some(v) => *v,
        };
        if !is_kind {
            continue;
        }
        build(i);
        if let Some(_) = unk0c {
            let _layer = va_00912820_layer(unk0c);
            apply_extra(_layer);
        }
        done += 1;
    }
    done
}

/// VA 0091bfd0: 前処理シーム (list) → value = payload があれば
/// payload->value、無ければ 0.0 とし、テキスト追加シーム
/// (value) → node = payload があれば payload の node、無ければ
/// 0 とし、node があれば creator 検索シーム → creator があれば
/// 登録シーム → 構築シーム (list) の順。
pub fn va_0091bfd0_describe(
    payload: Option<(f32, Option<u64>)>,
    pre: impl Fn(),
    append_text: impl Fn(f32),
    find_creator: impl Fn(u64) -> Option<u64>,
    register: impl Fn(u64),
    build: impl Fn(),
) {
    pre();
    let value = payload.map(|p| p.0).unwrap_or(0.0);
    append_text(value);
    let node = payload.and_then(|p| p.1);
    if let Some(node) = node {
        if let Some(creator) = find_creator(node) {
            register(creator);
            build();
        }
    }
}

/// VA 0091d510 の主処理要素: config を組み立て (0091d510_config)、
/// config 適用シーム → 形状生成シーム (basisA, basisB, radius)
/// → 初期化シーム → child があれば付着シーム (input, child) の順。
pub fn va_0091d510_build(
    radius: f32,
    input: i32,
    apply_config: impl Fn(&crate::hk_capsule_surface::CapsuleConfig),
    create_shape: impl Fn() -> Option<u64>,
    init_shape: impl Fn(u64),
    attach_child: impl Fn(i32, u64),
) {
    let config = crate::hk_capsule_surface::va_0091d510_config(radius);
    apply_config(&config);
    if let Some(shape) = create_shape() {
        init_shape(shape);
        attach_child(input, shape);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn layer_00912820() {
        assert_eq!(va_00912820_layer(None), 0);
        assert_eq!(va_00912820_layer(Some(0b11111 << 6)), 0x1f);
        assert_eq!(va_00912820_layer(Some(0b10101 << 6 | 0x3f)), 0b10101);
    }

    #[test]
    fn build_00912820() {
        let entries = [None, Some((false, None)), Some((true, Some(64))), Some((true, None))];
        let log = RefCell::new(Vec::new());
        let done = va_00912820_build(
            &entries,
            |i| log.borrow_mut().push(format!("b{}", i)),
            |layer| log.borrow_mut().push(format!("x{}", layer)),
        );
        assert_eq!(done, 2);
        assert_eq!(*log.borrow(), vec!["b2", "x1", "b3"]);
    }

    #[test]
    fn describe_0091bfd0() {
        let log = RefCell::new(Vec::new());
        va_0091bfd0_describe(
            Some((2.5, Some(9))),
            || log.borrow_mut().push("pre".into()),
            |v| log.borrow_mut().push(format!("text{}", v)),
            |_| Some(3),
            |_| log.borrow_mut().push("reg".into()),
            || log.borrow_mut().push("build".into()),
        );
        assert_eq!(*log.borrow(), vec!["pre", "text2.5", "reg", "build"]);
        let log2 = RefCell::new(Vec::new());
        va_0091bfd0_describe(
            None,
            || {},
            |v| log2.borrow_mut().push(v),
            |_| None,
            |_| {},
            || {},
        );
        assert_eq!(*log2.borrow(), vec![0.0]);
    }
}
