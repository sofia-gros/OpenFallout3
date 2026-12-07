//! B014 下書き: 条件値の計算、テクスチャマップ複写、ソースからの複写、処理対象の転送。
//!
//! 台帳トレースの分岐・代入順序を写したもの。

/// 条件関数の引数情報（参照・記録・基底）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConditionInput {
    /// 参照が有効（仮想関数チェック通過）か。
    pub refr_valid: bool,
    /// 基底があるか。
    pub has_base: bool,
    /// 現在の記録が取得できるか。
    pub has_record: bool,
    /// 記録のグループ。
    pub record_group: usize,
    /// 記録の種別。
    pub record_type: i32,
    /// 記録の特殊フラグ。
    pub record_special: bool,
    /// 基底の種別（カテゴリ表の第 2 添字）。
    pub base_kind: i32,
    /// 基底に付随するスクリプト情報 (種別, 値)。
    pub script: Option<(i32, usize)>,
}

/// 条件値の計算。
///
/// 結果は先に 0.0 を書く。参照・基底・記録がそろえばカテゴリ表
/// （`category_of(group, base_kind)`）で種別を引き、記録種別 18 かつ
/// 特殊フラグありなら種別 10 に差し替える。種別→値の対応は元の switch
/// どおり（42 はスクリプト情報で 45.0／値表／種別表に分岐、該当なしは -1.0）。
/// コンソールモード時の記録シーム呼び出しと true 返却は、参照チェックの
/// 成否によらず常に行われる。
pub fn condition_value(
    input: Option<&ConditionInput>,
    category_of: &dyn Fn(usize, i32) -> i32,
    script_values: &[f32; 7],
    script_types: &[f32; 4],
    console_mode: bool,
    log: &mut dyn FnMut(f64),
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if let Some(input) = input {
        if input.refr_valid && input.has_base && input.has_record {
            let mut kind = category_of(input.record_group, input.base_kind);
            if input.record_type == 18 && input.record_special {
                kind = 10;
            }
            *result = match kind {
                0 => 0.0,
                2 => 1.0,
                3 => 2.0,
                13 => 3.0,
                12 => 4.0,
                16 => 5.0,
                20 => 6.0,
                1 => 7.0,
                4 => 8.0,
                18 => 9.0,
                5 => 10.0,
                6 => 11.0,
                7 => 12.0,
                9 => 13.0,
                8 => 14.0,
                15 => 15.0,
                10 => 16.0,
                53 => 17.0,
                11 => 18.0,
                14 => 19.0,
                17 => 20.0,
                22 => 21.0,
                23 => 22.0,
                24 => 23.0,
                25 => 24.0,
                27 => 27.0,
                28 => 28.0,
                29 => 29.0,
                30 => 30.0,
                31 => 31.0,
                32 => 32.0,
                33 => 33.0,
                34 => 34.0,
                35 => 35.0,
                36 => 36.0,
                37 => 37.0,
                38 => 38.0,
                39 => 39.0,
                40 => 40.0,
                44 => 41.0,
                50 => 42.0,
                49 => 43.0,
                47 => 44.0,
                42 => {
                    let mut r = 45.0;
                    if let Some((skind, svalue)) = input.script {
                        if skind == 3 {
                            let index = svalue + 1;
                            if index < 7 {
                                r = script_values[index] as f64;
                            }
                        } else if skind >= 0 && (skind as u32) < 4 {
                            r = script_types[skind as usize] as f64;
                        }
                    }
                    r
                }
                43 => 46.0,
                41 => 47.0,
                51 => 49.0,
                52 => 50.0,
                _ => -1.0,
            };
        }
    }
    if console_mode {
        log(*result);
    }
    true
}

/// テクスチャ変換（平行移動・回転・スケール・付随データ・方式）。
#[derive(Debug, Clone, PartialEq)]
pub struct TextureTransform {
    /// 平行移動。
    pub translate: [f32; 2],
    /// 回転。
    pub rotate: f32,
    /// スケール。
    pub scale: [f32; 2],
    /// 付随データ ID。
    pub nav_data: usize,
    /// 変換方式。
    pub method: i32,
}

/// テクスチャマップ（フラグ・テクスチャ・任意の変換）。
#[derive(Debug, Clone, PartialEq)]
pub struct TextureMap {
    /// フラグ。
    pub flags: u16,
    /// テクスチャ ID。
    pub texture: usize,
    /// 変換（あれば複製される）。
    pub transform: Option<TextureTransform>,
}

/// テクスチャマップの複写構築: フラグとテクスチャを引き継ぎ、
/// 変換があれば各ゲッタ値から新しい変換を作る。無ければ無し。
pub fn copy_texture_map(source: &TextureMap) -> TextureMap {
    let transform = source.transform.as_ref().map(|t| TextureTransform {
        translate: t.translate,
        rotate: t.rotate,
        scale: t.scale,
        nav_data: t.nav_data,
        method: t.method,
    });
    TextureMap { flags: source.flags, texture: source.texture, transform }
}

/// 参照カウンタつきブロック（複写元の後始末対象）。
#[derive(Debug, Clone, PartialEq)]
pub struct RefBlock {
    /// 所有者 ID（クリアされる）。
    pub owner: Option<usize>,
    /// サイズ（0 でなければ参照を減らす）。
    pub size: usize,
    /// 参照数。
    pub references: i32,
    /// 破棄されたか。
    pub deleted: bool,
}

/// 複写先。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct CopyDestination {
    /// ノード複写の受け口（複写シームの記録用）。
    pub node: usize,
    /// 値 0x0c。
    pub value0c: i32,
    /// 値 0x10。
    pub value10: i32,
    /// 種別。
    pub kind: i32,
    /// 参照ブロック。
    pub reference: Option<RefBlock>,
}

/// 複写元。
#[derive(Debug, Clone, PartialEq)]
pub struct CopySource {
    /// ノード ID。
    pub node: usize,
    /// 値 0x14。
    pub value14: i32,
    /// 値 0x18。
    pub value18: i32,
    /// 種別。
    pub kind: i32,
}

/// ソースからの複写: 元と複写元があれば ノード複写 → 値 2 つと種別を写して戻る。
/// そうでなければ参照ブロックの後始末（所有者クリア、参照を減らして
/// 0 になれば破棄）を行い、参照と値 2 つを 0 にする（種別は触らない）。
pub fn copy_from_source(
    self_present: bool,
    source: Option<&CopySource>,
    dest: &mut CopyDestination,
    copy_node: &mut dyn FnMut(usize) -> usize,
) {
    if self_present {
        if let Some(source) = source {
            dest.node = copy_node(source.node);
            dest.value0c = source.value14;
            dest.value10 = source.value18;
            dest.kind = source.kind;
            return;
        }
    }
    if let Some(block) = &mut dest.reference {
        block.owner = None;
        if block.size != 0 {
            block.references -= 1;
            if block.references == 0 {
                block.deleted = true;
            }
        }
    }
    dest.reference = None;
    dest.value0c = 0;
    dest.value10 = 0;
}

/// 処理対象ホルダのシーム。
pub trait ProcessTargetSeam {
    /// 対象の処理を実行する。
    fn process(&mut self, arg: usize);
}

/// ホルダ経由の処理: ホルダと対象があれば対象の処理を呼ぶ。
pub fn process_target<S: ProcessTargetSeam>(target: Option<&mut S>, arg: usize) {
    if let Some(target) = target {
        target.process(arg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn condition_mapping() {
        let input = ConditionInput {
            refr_valid: true,
            has_base: true,
            has_record: true,
            record_group: 0,
            record_type: 0,
            record_special: false,
            base_kind: 0,
            script: None,
        };
        let mut result = 99.0;
        let mut logged = Vec::new();
        let ok = condition_value(
            Some(&input),
            &|_, _| 13,
            &[0.0; 7],
            &[0.0; 4],
            false,
            &mut |v| logged.push(v),
            &mut result,
        );
        assert!(ok);
        assert_eq!(result, 3.0);
        // 記録種別 18 + 特殊 → 種別 10 → 16.0
        let input2 = ConditionInput { record_type: 18, record_special: true, ..input };
        condition_value(Some(&input2), &|_, _| 0, &[0.0; 7], &[0.0; 4], false, &mut |_| {}, &mut result);
        assert_eq!(result, 16.0);
        // 該当なし種別 → -1.0
        condition_value(Some(&input), &|_, _| 99, &[0.0; 7], &[0.0; 4], false, &mut |_| {}, &mut result);
        assert_eq!(result, -1.0);
        // 無効な参照 → 0.0 のまま
        condition_value(None, &|_, _| 13, &[0.0; 7], &[0.0; 4], false, &mut |_| {}, &mut result);
        assert_eq!(result, 0.0);
    }

    #[test]
    fn condition_console_and_return_always() {
        // 無効な参照でもコンソール記録は呼ばれ、戻り値は常に true。
        let mut result = 99.0;
        let mut logged = Vec::new();
        let ok = condition_value(None, &|_, _| 13, &[0.0; 7], &[0.0; 4], true, &mut |v| logged.push(v), &mut result);
        assert!(ok);
        assert_eq!(result, 0.0);
        assert_eq!(logged, vec![0.0]);
    }

    #[test]
    fn condition_script_branch() {
        let input = ConditionInput {
            refr_valid: true,
            has_base: true,
            has_record: true,
            record_group: 0,
            record_type: 0,
            record_special: false,
            base_kind: 0,
            script: Some((3, 2)),
        };
        let mut result = 0.0;
        let values = [10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0];
        condition_value(Some(&input), &|_, _| 42, &values, &[0.0; 4], false, &mut |_| {}, &mut result);
        // index = 2 + 1 = 3 → values[3]
        assert_eq!(result, 13.0);
    }

    #[test]
    fn copy_map_and_source() {
        let map = TextureMap {
            flags: 3,
            texture: 7,
            transform: Some(TextureTransform {
                translate: [1.0, 2.0],
                rotate: 0.5,
                scale: [2.0, 2.0],
                nav_data: 9,
                method: 1,
            }),
        };
        let copied = copy_texture_map(&map);
        assert_eq!(copied, map);
        let src = CopySource { node: 5, value14: 11, value18: 22, kind: 3 };
        let mut dest = CopyDestination::default();
        copy_from_source(true, Some(&src), &mut dest, &mut |n| n + 100);
        assert_eq!(dest.node, 105);
        assert_eq!(dest.value0c, 11);
        assert_eq!(dest.kind, 3);
        // 元なし → 後始末経路
        let mut dest2 = CopyDestination {
            reference: Some(RefBlock { owner: Some(1), size: 4, references: 1, deleted: false }),
            value0c: 9,
            value10: 9,
            ..Default::default()
        };
        copy_from_source(false, None, &mut dest2, &mut |n| n);
        assert_eq!(dest2.value0c, 0);
        assert!(dest2.reference.is_none());
    }
}

/// 仮想テーブル先頭スロットの呼び出しシーム。
pub trait FirstSlotSeam {
    /// 先頭スロットを引数付きで呼ぶ。
    fn call_first_slot(&mut self, arg: i32);
}

/// 先頭スロット呼び出し本体: 引数 0 で呼ぶだけ。
pub fn call_first_slot_with_zero<S: FirstSlotSeam>(seam: &mut S) {
    seam.call_first_slot(0);
}
