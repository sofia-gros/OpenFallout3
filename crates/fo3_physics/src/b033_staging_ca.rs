//! B033 ドラフト: 00ca 台帳ブロック (インデックス前進、四元数の
//! 軸分解、速度コントローラ、時刻コントローラ装着、所有者有効
//! 判定、色適用、スロット登録)。
//!
//! 形状更新は部分着地 (本体の子形状ループはシーム)。定数類は
//! 引数として受け取る。外部依存は名前付きシームとして明示する。

/// 4 成分ベクトル / 四元数。
pub type Vec4 = [f32; 4];

/// インデックス表 (上限・開始位置列・区間長列)。
#[derive(Clone, Debug)]
pub struct IndexTable {
    /// 上限 (フィールド 08)
    pub limit: u32,
    /// 開始位置列 (フィールド 14 の各要素の先頭値)
    pub starts: Vec<u32>,
    /// 区間長列 (フィールド 24 の各要素の第 2 値)
    pub lengths: Vec<u32>,
}

/// パックされたインデックスを 1 つ進める。上位バイトが種別、
/// 下位 24 ビットが位置。位置 +1 が上限以上なら失敗値
/// 0xffffffff。種別までの区間長の累積より開始位置が小さく
/// なければ種別を 1 進める。
pub fn advance_packed_index(table: &IndexTable, packed: u32) -> u32 {
    let mut kind = packed >> 24;
    let v = (packed & 0x00ff_ffff) + 1;
    if v >= table.limit {
        return 0xffff_ffff;
    }
    let mut sum = 0u32;
    for i in 0..=(kind as usize) {
        sum += table.lengths[i];
    }
    let w = table.starts[v as usize];
    if w >= sum {
        kind += 1;
    }
    (v & 0x00ff_ffff) | (kind << 24)
}

/// 四元数の乗算 (ハミルトン積)。
pub fn quaternion_multiply(a: &Vec4, b: &Vec4) -> Vec4 {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

/// 四元数を軸まわりの成分へ分解する。自身のコピーを軸調整
/// シームへ通し、その共役と自身の積の角度を取り、軸との内積と
/// 積の w の積が負なら角度を反転する。戻り値は (調整後, 角度)。
pub fn quaternion_axis_decomposition(
    quaternion: &Vec4,
    axis: &Vec4,
    adjust: &mut dyn FnMut(&mut Vec4, &Vec4),
) -> (Vec4, f32) {
    let mut rest = *quaternion;
    adjust(&mut rest, axis);
    let conjugate = [-rest[0], -rest[1], -rest[2], rest[3]];
    let r = quaternion_multiply(&conjugate, quaternion);
    let angle = 2.0 * r[3].clamp(-1.0, 1.0).acos();
    let mut angle_out = angle;
    let dot = axis[1] * r[1] + axis[0] * r[0] + axis[2] * r[2];
    if dot * r[3] < 0.0 {
        angle_out = -angle;
    }
    (rest, angle_out)
}

/// 速度コントローラの適用。プロパティがあり割合が 1 未満で、
/// 保持者と剛体があれば速度を 100 倍して適用シームを呼ぶ。
pub fn velocity_controller_apply(
    fraction: Option<f32>,
    body: Option<u64>,
    amount: f32,
    velocity: &Vec4,
    apply: &mut dyn FnMut(u64, f32, &Vec4),
) {
    if let Some(fraction) = fraction {
        if fraction < 1.0 {
            if let Some(body) = body {
                let scaled = [
                    velocity[0] * 100.0,
                    velocity[1] * 100.0,
                    velocity[2] * 100.0,
                    velocity[3] * 100.0,
                ];
                apply(body, amount, &scaled);
            }
        }
    }
}

/// 時刻コントローラ。
#[derive(Clone, Copy, Debug, Default)]
pub struct TimeController {
    /// ベクトル値
    pub vec: Vec4,
    /// フィールド 0c
    pub field_0c: f32,
    /// フィールド 10
    pub field_10: f32,
    /// フィールド 14
    pub field_14: f32,
    /// フィールド 18
    pub field_18: f32,
    /// フラグ (下位ビットを書き換える)
    pub flags: u16,
}

/// 時刻コントローラ装着の定数群。
#[derive(Clone, Copy, Debug)]
pub struct TimeControllerConstants {
    /// 補助スケールへ掛ける定数
    pub aux_scale_factor: f32,
    /// バイアス換算の倍率 (倍精度)
    pub bias_factor: f64,
    /// フィールド 18 へ書く値
    pub field_18_value: f32,
    /// 仕上げ呼び出しの引数
    pub finish_arg: f32,
}

/// 補助データ (スケール元と剛体係数)。
#[derive(Clone, Copy, Debug)]
pub struct TimeControllerAux {
    /// スケール値
    pub scale: f32,
    /// 剛体係数 (フィールド 184)
    pub body_factor: f64,
    /// 補助データが有効かどうか (フィールド 10 の有無)
    pub present: bool,
}

/// 対象へ時刻コントローラを装着する (部分着地: コントローラ
/// 取得/生成と補助取得はシーム)。対象が無ければ第 1 引数を
/// 対象とし、コントローラが無ければ生成して装着シームを呼ぶ。
/// 補助があれば入力ベクトルをスケールし、バイアス分を加える。
/// 最後にコントローラの各フィールドを設定し仕上げシームを呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn attach_time_controller(
    controller: &mut Option<TimeController>,
    create: &mut dyn FnMut() -> TimeController,
    on_created: &mut dyn FnMut(&TimeController),
    aux: Option<TimeControllerAux>,
    input: &Vec4,
    constants: &TimeControllerConstants,
    finish: &mut dyn FnMut(f32),
) {
    if controller.is_none() {
        let created = create();
        on_created(&created);
        *controller = Some(created);
    }
    let ctrl = controller.as_mut().unwrap();
    let mut v = *input;
    if let Some(aux) = aux {
        if aux.present {
            let scale = constants.aux_scale_factor * aux.scale;
            for c in v.iter_mut() {
                *c *= scale;
            }
            let bias = (aux.body_factor * constants.bias_factor) as f32;
            let t = [v[0] * bias, v[1] * bias, v[2] * bias, v[3] * bias];
            for i in 0..4 {
                v[i] += t[i];
            }
        }
    }
    ctrl.vec = v;
    ctrl.field_14 = 0.0;
    ctrl.field_18 = constants.field_18_value;
    ctrl.flags = (ctrl.flags & 0xfff5) | 5;
    ctrl.field_10 = 0.0;
    ctrl.field_0c = 1.0;
    finish(constants.finish_arg);
}

/// 所有者の有効判定。無効でなければ検証シームを呼び、真なら
/// トークン生成シームの結果で通知シームを呼ぶ。
pub fn owner_validate_and_notify(
    disabled: bool,
    target: u64,
    validate: &mut dyn FnMut(u64) -> bool,
    make_token: &mut dyn FnMut(i32, i32, i32, i32) -> u64,
    notify: &mut dyn FnMut(u64, u64),
) -> bool {
    let mut result = false;
    if !disabled {
        result = validate(target);
        if result {
            let token = make_token(0x1e, 0x82, 0, 0x14);
            notify(target, token);
        }
    }
    result
}

/// 色適用の結果。
#[derive(Clone, Copy, Debug)]
pub struct AppliedColor {
    /// RGB
    pub rgb: [f32; 3],
    /// アルファ (書き込み値 = 補正後アルファ × アルファ倍率)
    pub alpha_written: f32,
}

/// 色を適用する (部分着地: 適用先オブジェクトへの書き込み値の
/// 計算が中核で、最終適用はシーム)。処理済みフラグが立ってい
/// れば何もしない。保持者経由で色が取れればその色とアルファ、
/// そうでなければノード色 (または既定色 B) へ倍率を掛けた色と
/// アルファ 1 を使う。アルファが正でなければ 1 に戻す。
#[allow(clippy::too_many_arguments)]
pub fn apply_node_color(
    done_flag: u8,
    via_holder: bool,
    source_color: Option<[f32; 4]>,
    node_color: Option<[f32; 3]>,
    default_color_a: &[f32; 4],
    default_color_b: &[f32; 3],
    rgb_multiplier: f64,
    alpha_scale: f32,
    apply: &mut dyn FnMut(&AppliedColor),
) -> Option<AppliedColor> {
    if done_flag != 0 {
        return None;
    }
    let (rgb, alpha) = if via_holder {
        let color = source_color.unwrap_or(*default_color_a);
        ([color[0], color[1], color[2]], color[3])
    } else {
        let base = node_color.unwrap_or(*default_color_b);
        (
            [
                (base[0] as f64 * rgb_multiplier) as f32,
                (base[1] as f64 * rgb_multiplier) as f32,
                (base[2] as f64 * rgb_multiplier) as f32,
            ],
            1.0,
        )
    };
    let alpha = if !(alpha > 0.0) { 1.0 } else { alpha };
    let applied = AppliedColor {
        rgb,
        alpha_written: alpha * alpha_scale,
    };
    apply(&applied);
    Some(applied)
}

/// スロット登録レコード。
#[derive(Clone, Copy, Debug)]
pub struct SlotRecord {
    /// ベクトル (四元数)
    pub vec: Vec4,
    /// フィールド 10 (第 3 引数)
    pub field_10: i32,
    /// フィールド 14 (元データの参照トークン)
    pub field_14: u64,
    /// フィールド 18 (0x30)
    pub field_18: i32,
    /// フィールド 1c (第 5 引数)
    pub field_1c: i32,
}

/// スロット登録先オブジェクトのフィールド。
#[derive(Clone, Copy, Debug, Default)]
pub struct SlotObject {
    /// フィールド 04 (元データ ID)
    pub field_04: u64,
    /// フィールド 08 (先データのフィールド 14 トークン)
    pub field_08: u64,
    /// フィールド 0c (第 6 引数)
    pub field_0c: i32,
    /// フィールド 10 (第 7 引数)
    pub field_10: i32,
    /// フィールド 44 (元データ有効時のみ、先のフィールド 10)
    pub field_44: u64,
}

/// スロットへ登録する。オブジェクトの各フィールドを設定し、
/// レコードを組み立てて登録シームを呼ぶ (プロファイル記録は
/// 計測専用のため省略)。
#[allow(clippy::too_many_arguments)]
pub fn register_slot(
    object: &mut SlotObject,
    base: u64,
    source_id: u64,
    source_ref_token: u64,
    source_has_data: bool,
    source_vec: &Vec4,
    dest_field_14: u64,
    dest_field_10: u64,
    a2: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    register: &mut dyn FnMut(u64, &SlotRecord, u64),
) {
    object.field_04 = source_id;
    // 先データが無ければ 0 (呼び出し側が dest_field_14 = 0 で表す)
    object.field_08 = dest_field_14;
    object.field_0c = a5;
    object.field_10 = a6;
    object.field_44 = if source_has_data { dest_field_10 } else { 0 };
    let record = SlotRecord {
        vec: *source_vec,
        field_10: a2,
        field_14: source_ref_token,
        field_18: 0x30,
        field_1c: a4,
    };
    register(base, &record, source_id);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advance_index() {
        let table = IndexTable {
            limit: 10,
            starts: vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            lengths: vec![3, 4, 5],
        };
        // kind 0, v=1: sum = 3; starts[1]=0 < 3 -> kind stays
        assert_eq!(advance_packed_index(&table, 0), 1);
        // kind 1, v=2: sum = 3+4=7; starts[2]=0 < 7
        assert_eq!(advance_packed_index(&table, 0x0100_0001), 0x0100_0002);
        assert_eq!(advance_packed_index(&table, 9), 0xffff_ffff);
    }

    #[test]
    fn quaternion_identity_angle() {
        let (_, angle) = quaternion_axis_decomposition(
            &[0.0, 0.0, 0.0, 1.0],
            &[1.0, 0.0, 0.0, 0.0],
            &mut |_, _| {},
        );
        assert!(angle.abs() < 1e-6);
    }

    #[test]
    fn velocity_and_owner() {
        let mut applied: Vec<f32> = Vec::new();
        velocity_controller_apply(Some(0.5), Some(3), 2.0, &[1.0, 2.0, 3.0, 4.0], &mut |_, _, v| {
            applied = v.to_vec()
        });
        assert_eq!(applied, vec![100.0, 200.0, 300.0, 400.0]);
        velocity_controller_apply(Some(1.0), Some(3), 2.0, &[1.0; 4], &mut |_, _, _| {
            panic!("should not apply")
        });
        let mut notified = false;
        assert!(owner_validate_and_notify(
            false,
            5,
            &mut |_| true,
            &mut |a, b, c, d| (a + b + c + d) as u64,
            &mut |_, _| notified = true,
        ));
        assert!(notified);
    }
}
