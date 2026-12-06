//! B092 ドラフト (キャラクタコントローラ状態系・部分着地)。
//! 根拠: 台帳 ledger-G028 のトレース (正典 f3blk_00960000_o2.cpp)。
//! 中核のステップ関数 (原典アドレス 00a062a0) と位置取得はシーム。

use crate::nw_b092_types::*;

/// VA 0096b1c0 / 0096b630 共通のステップ入力パラメータ。
#[derive(Clone, Copy, Debug, Default)]
pub struct StepParams {
    pub factor: f32,
    pub v10: V4,
    pub v20: V4,
    pub v30: V4,
    pub v40: V4,
    pub f50: [f32; 4],
    pub f60: f32,
    pub v70: V4,
}

/// VA 0096b1c0 のコントローラ状態 (抜粋)。
#[derive(Clone, Copy, Debug, Default)]
pub struct ControllerState {
    pub v390: V4,
    pub v370: V4,
    pub v360: V4,
    pub v320: V4,
    pub f344: f32,
    pub f340: f32,
    pub f348: f32,
    pub f3c0: f32,
    pub f3d8: f32,
    pub f3c8: f32,
    pub f388: V4,
    pub state350: i32,
    pub body_velocity: V4,
    pub fallback_calls: u32,
}

/// VA 0096b1c0: v390.x が -1e8 未満なら v390.x を 0 にし factor=1.0 で
/// ステップシームを呼ぶ。そうでなければ factor=f3c0 でステップし、
/// f3d8 > 0 なら v360 方向成分を差し替える補正を行い、位置 z が f3c8
/// より大きければ剛体速度 × f3d8 を加える。最後に state350 が 0xb で
/// なければフォールバックシームを呼ぶ。大域定数 f60 はシーム引数。
pub fn controller_step(
    c: &mut ControllerState,
    global_f60: f32,
    step: impl Fn(&StepParams, &mut V4),
    position: impl Fn() -> V4,
    mut fallback: impl FnMut(),
) {
    let v = c.v390;
    if c.v390.x < -100000000.0 {
        c.v390.x = 0.0;
        let input = StepParams {
            factor: 1.0,
            v10: c.v370,
            v20: c.v360,
            v30: c.v360,
            v40: v,
            f50: [c.f344, c.f340, c.f348, 0.0],
            f60: global_f60,
            v70: c.v320,
        };
        let mut out = v;
        step(&input, &mut out);
    } else {
        let input = StepParams {
            factor: c.f3c0,
            v10: c.v370,
            v20: c.v360,
            v30: c.v360,
            v40: v,
            f50: [c.f344, c.f340, c.f348, 0.0],
            f60: global_f60,
            v70: c.v320,
        };
        let mut out = v;
        step(&input, &mut out);
        let t = c.f3d8;
        if t > 0.0 {
            let mut d = c.v360.dot3(out);
            d = -d;
            out = out.add_mul4(d, c.v360);
            let d2 = input.v40.dot3(c.v360);
            out = out.add_mul4(d2, c.v360);
        }
        let pos = position();
        if pos.z > c.f3c8 {
            let vel = c.body_velocity.mul4(t);
            out = out.add_mul4(1.0, V4::new(
                c.f388.x * vel.x,
                c.f388.y * vel.y,
                c.f388.z * vel.z,
                c.f388.w * vel.w,
            ));
        }
        c.v390 = out;
    }
    if c.state350 != 0xb {
        fallback();
        c.fallback_calls += 1;
    }
}

/// VA 0096b630 のキャラクタオブジェクト (抜粋)。
#[derive(Clone, Copy, Debug, Default)]
pub struct CharState {
    pub flags: u32,
    pub state: i32,
    pub f3d4: f32,
    pub b4a0: i32,
    pub v4b0: V4,
    pub f3c0: f32,
    pub v370: V4,
    pub normal: V4,
    pub v320: V4,
    pub vel: V4,
    pub f344: f32,
    pub f340: f32,
    pub f08: f32,
    pub f3d8: f32,
    pub f388: V4,
    pub sub_dir: V4,
    pub fallback_calls: u32,
    pub finalize_calls: u32,
}

/// VA 0096b630 のシーム群。
pub struct CharSeams<'a> {
    /// FUN_008ed050 相当: 小さい値を返す判定量。
    pub probe_value: &'a dyn Fn() -> f64,
    /// FUN_008ea1f0 相当: 位置ベクトル取得。
    pub position: &'a dyn Fn() -> V4,
    /// ステップ関数 (00a062a0)。
    pub step: &'a dyn Fn(&StepParams, &mut V4),
    /// サブオブジェクトの方向取得は sub_dir フィールドで代替済み。
    pub fallback: &'a dyn Fn(),
    pub finalize: &'a dyn Fn(),
}

/// VA 0096b630: フラグ bit8 が立てば状態を 0 にしフラグへ 0x80 を立てる。
/// 状態 11 かつ f3d4 > 1 かつ probe < 0.10000000149011612 なら状態 0・
/// b4a0=1・位置を記録。状態が 11 でなければ、状態 1 なら 11 へ、それ
/// 以外は f3d4=0 にしてフォールバックを呼び戻る。速度が正なら
/// ステップと法線成分の差し替え、サブ方向 × f3d8 の加算を行い、
/// 最後に finalize シームを呼ぶ。定数 (FUN_00f79acc と大域値) はシーム。
pub fn char_state_update(
    obj: &mut CharState,
    speed_factor_const: f32,
    speed_bias_const: f32,
    seams: &CharSeams,
) {
    if ((obj.flags >> 8) & 1) == 1 {
        obj.state = 0;
        obj.flags |= 0x80;
    }
    if obj.state == 11 && obj.f3d4 > 1.0 && (seams.probe_value)() < 0.10000000149011612 {
        obj.state = 0;
        obj.b4a0 = 1;
        obj.v4b0 = (seams.position)();
    }
    if obj.state != 11 {
        if obj.state == 1 {
            obj.state = 11;
        } else {
            obj.f3d4 = 0.0;
            (seams.fallback)();
            obj.fallback_calls += 1;
            return;
        }
    }
    let speed = obj.f3c0;
    if speed > 0.0 {
        let mut params = StepParams {
            factor: if (obj.flags & 0x1800) != 0 {
                1.0
            } else {
                speed * speed_factor_const + speed_bias_const
            },
            v10: obj.v370,
            v20: obj.normal,
            v30: obj.normal,
            v40: obj.vel,
            f50: [obj.f344, obj.f340, 0.0, 0.0],
            f60: obj.f08,
            v70: obj.v320,
        };
        params.f50 = [obj.f344, obj.f340, 0.0, 0.0];
        let mut vel = obj.vel;
        (seams.step)(&params, &mut vel);
        let d = vel.dot3(obj.normal);
        vel = vel.add_mul4(-d, obj.normal);
        let d2 = obj.normal.dot3(params.v40);
        vel = vel.add_mul4(d2, obj.normal);
        obj.vel = vel;
    }
    let dir = obj.sub_dir.mul4(obj.f3d8);
    obj.vel = V4::add4(obj.vel, V4::new(
        obj.f388.x * dir.x,
        obj.f388.y * dir.y,
        obj.f388.z * dir.z,
        obj.f388.w * dir.w,
    ));
    (seams.finalize)();
    obj.finalize_calls += 1;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn controller_reset_branch() {
        let mut c = ControllerState {
            v390: V4::new(-2.0e8, 1.0, 2.0, 3.0),
            state350: 0xb,
            ..Default::default()
        };
        controller_step(&mut c, 0.5, |_p, _o| {}, || V4::default(), || {});
        assert_eq!(c.v390.x, 0.0);
        assert_eq!(c.fallback_calls, 0);
    }

    #[test]
    fn controller_normal_branch_fallback() {
        let mut c = ControllerState {
            v390: V4::new(1.0, 0.0, 0.0, 0.0),
            f3c0: 2.0,
            state350: 3,
            ..Default::default()
        };
        controller_step(&mut c, 0.5, |_p, _o| {}, || V4::default(), || {});
        assert_eq!(c.fallback_calls, 1);
    }

    #[test]
    fn char_state_flag_and_fallback() {
        let probe = Cell::new(1.0f64);
        let seams = CharSeams {
            probe_value: &|| probe.get(),
            position: &|| V4::new(9.0, 8.0, 7.0, 0.0),
            step: &|_p, _o| {},
            fallback: &|| {},
            finalize: &|| {},
        };
        let mut obj = CharState {
            flags: 0x100,
            state: 5,
            ..Default::default()
        };
        char_state_update(&mut obj, 0.0, 0.0, &seams);
        // bit8 で状態 0 化と 0x80、状態 0 は 11/1 でないためフォールバック。
        assert_eq!(obj.state, 0);
        assert_eq!(obj.flags & 0x80, 0x80);
        assert_eq!(obj.fallback_calls, 1);
        // 状態 1 -> 11 へ遷移し finalize まで進む。
        let mut obj2 = CharState {
            state: 1,
            ..Default::default()
        };
        char_state_update(&mut obj2, 0.0, 0.0, &seams);
        assert_eq!(obj2.state, 11);
        assert_eq!(obj2.finalize_calls, 1);
    }
}
