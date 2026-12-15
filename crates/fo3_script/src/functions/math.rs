//! # 数値・環境・ユーティリティ関数
//! 参照元: references/openmw/components/esm4/script.hpp

use crate::parser::Expr;
use crate::vm::{ScriptError, ScriptVm};
use fo3_esm::FormId;

/// 正典の共有乱数生成器 (0x0044a2d0 の Generator, FUN_0086c460 / FUN_0086c4b0) の再現。
/// 初期 index は 625 で、初回生成時に種まきしてから捻る (正典どおり)。
struct CanonRng {
    state: [u32; 624],
    index: usize,
}

static CANON_RNG: std::sync::Mutex<CanonRng> = std::sync::Mutex::new(CanonRng {
    state: [0; 624],
    index: 625,
});

/// 共有生成器の生の生成値 1 つ (FUN_0086c4b0 の剰余前)。
fn canon_random_u32() -> u32 {
    let mut rng = CANON_RNG.lock().unwrap();
    if rng.index >= 624 {
        if rng.index == 625 {
            // 正典は GetTickCount() で種まきする。ここではシステム時刻ミリ秒で代替 (シーム)。
            let seed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as u32)
                .unwrap_or(42);
            rng.state[0] = seed;
            for i in 1..624 {
                rng.state[i] = rng.state[i - 1].wrapping_mul(69069);
            }
        }
        // MT19937 twist (正典 FUN_0086c4b0 のループそのまま、行列は {0, 0x9908b0df})
        for k in 0..227 {
            let v = (rng.state[k] & 0x8000_0000) | (rng.state[k + 1] & 0x7fff_ffff);
            rng.state[k] = rng.state[k + 397] ^ (v >> 1) ^ if v & 1 != 0 { 0x9908_b0df } else { 0 };
        }
        for k in 227..623 {
            let v = (rng.state[k] & 0x8000_0000) | (rng.state[k + 1] & 0x7fff_ffff);
            rng.state[k] =
                rng.state[k - 227] ^ (v >> 1) ^ if v & 1 != 0 { 0x9908_b0df } else { 0 };
        }
        let v = (rng.state[623] & 0x8000_0000) | (rng.state[0] & 0x7fff_ffff);
        rng.state[623] =
            rng.state[396] ^ (v >> 1) ^ if v & 1 != 0 { 0x9908_b0df } else { 0 };
        rng.index = 0;
    }
    let result = rng.state[rng.index];
    rng.index += 1;
    result
}

fn canon_random_percent() -> u32 {
    canon_random_u32() % 100
}

/// 共有生成器から [0, count) の一様インデックスを引く。
/// 原典の汎用リスト選択 FUN_00564650 (会話 INFO 選択等) は
/// `FUN_0086c4b0(-1) % count + 1` で 1 始まりの選択番号を作る。
/// FUN_0086c4b0(max) は生成値 % max のため、max = -1 (符号なし
/// 0xFFFFFFFF) の剰余を挟んでから count で割る。
pub fn canon_random_index(count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    ((canon_random_u32() % 0xFFFF_FFFF) as usize) % count
}

pub fn execute(
    cmd: &str,
    args: &[Expr],
    subject: Option<FormId>,
    vm: &mut ScriptVm,
) -> Result<Option<f32>, ScriptError> {
    match cmd {
        // GetSecondsPassed (ScriptFunction テーブル idx 12, 実行ハンドラ 0x00522eb0 →
        // 本体 0x0050ef00): 戻り値はフレーム経過秒数の大域値 DAT_01090bac。
        // 固定値 1/60 は原典に無い (旧実装の発明)。VM の delta_time がその対応物
        // (vm.rs の resolve_value も getsecondspassed に delta_time を返す)。
        "getsecondspassed" => Ok(Some(vm.delta_time)),
        // GetCurrentTime (idx 18, 実行ハンドラ 0x00522e90 → 本体 FUN_0050f250):
        // 本体は時刻保持オブジェクト DAT_01079f68 の FUN_006e2a90() (ゲーム内時刻) を返す。
        // シーム: 未設定時の既定 12.0 は原典で裏付けが取れていない (GameHour GLOB の
        // 初期値は ESM 側データであり本レーンでは未照合)。
        "getcurrenttime" => {
            // GLOB ストアのキーは ESM 実 EDID のケース ("GameHour")。
            // 小文字キーで引く旧実装は種値にも実値にも当たらず、常に
            // フォールバック 12.0 を返していた (Step 13 で修正)。
            // フォールバック 12.0 自体は DAT_00db99e8 の実測値で正典。
            let hour = vm.globals.get("GameHour").copied().unwrap_or(12.0);
            Ok(Some(hour))
        }
        // GetRandomPercent (idx 77, 実行ハンドラ 0x005260e0 → 本体 0x00510a50):
        // 本体は共有生成器 (0x0044a2d0 が返す単一 Generator) の
        // FUN_0086c4b0(100) を返す = 生成値 % 100 で 0〜99。
        // 生成器の正典仕様 (f3blk_00860000_o2.cpp):
        //   種まき FUN_0086c460(seed): state[0]=seed, state[i]=state[i-1]*69069
        //   生成 FUN_0086c4b0: index>=624 で捻り (MT19937 の twist, 行列 {0, 0x9908b0df}),
        //   テンパリング無しで state[index++] を返し、maximum で剰余。
        //   初回 (index==625) は GetTickCount() で種まきする。
        // 旧実装の「現在時刻ミリ秒 % 100」は原典に無い発明 (同一ミリ秒内の連続呼出が
        // 同値になる等、生成器の挙動と異なる) のため、正典生成器へ置き換えた。
        // シーム: 種の出所のみ GetTickCount の代替としてシステム時刻ミリ秒を使う。
        "getrandompercent" => Ok(Some(canon_random_percent() as f32)),
        // FUN_GetGlobalValue = 74
        "getglobalvalue" => {
            if !args.is_empty() {
                if let Expr::Variable(ref name) = args[0] {
                    let val = vm.resolve_value(name, subject);
                    return Ok(Some(val));
                }
            }
            Ok(Some(0.0))
        }
        // SetGlobalValue
        // 非正典・シーム: ScriptFunction テーブルに SetGlobalValue は存在しない
        // (GetGlobalValue idx 74 のみ)。移植側の便宜コマンドとして残す未同定シーム。
        "setglobalvalue" => {
            if args.len() >= 2 {
                if let Expr::Variable(ref name) = args[0] {
                    let val = vm.eval_ast_expr(&args[1], subject)?;
                    vm.globals.insert(name.to_ascii_lowercase(), val);
                }
            }
            Ok(Some(0.0))
        }
        // GetDayOfWeek (idx 170, 実行ハンドラ 0x00528d00 → 本体 FUN_00511ce0 →
        // FUN_006e2b60): (unsigned)GameDaysPassed % 7。日数ソースが無い場合の
        // 既定は 1.0 (FUN_006e2b60 のフォールバック) で、現行の unwrap_or(1.0) と一致。
        "getdayofweek" => {
            // キーは ESM 実 EDID のケース ("GameDaysPassed")。小文字キーで
            // 引く旧実装は常にフォールバック 1.0 へ落ち、実値 (初期値 5)
            // を読めていなかった (Step 13 で修正)。
            let days = vm.globals.get("GameDaysPassed").copied().unwrap_or(1.0) as u32;
            let dow = (days % 7) as f32;
            Ok(Some(dow))
        }
        // FUN_IsWin32 = 524
        "iswin32" => Ok(Some(1.0)),
        // FUN_IsPS3 = 523
        "isps3" => Ok(Some(0.0)),
        // FUN_IsXBox = 309
        "isxbox" => Ok(Some(0.0)),
        // abs [x]
        // 参照元: GECK Wiki `abs`
        // 数値の絶対値を算出する
        "abs" => {
            if !args.is_empty() {
                let val = vm.eval_ast_expr(&args[0], subject)?;
                return Ok(Some(val.abs()));
            }
            Ok(Some(0.0))
        }
        // Sin (idx 540, 実行ハンドラ FUN_0052ff60): 引数 = (Float, Int 任意)。
        // 第2引数 (inverse) が 0 でない場合は逆関数: 入力を [-1,1] にクランプし
        // asin して度数法 (×57.2957763671875) で返す。通常時は度数法→ラジアン
        // (×0.01745329238474369) して sin。旧実装は第2引数を無視していた。
        "sin" => {
            if !args.is_empty() {
                let val = vm.eval_ast_expr(&args[0], subject)?;
                let inverse = args.len() >= 2 && vm.eval_ast_expr(&args[1], subject)? != 0.0;
                if inverse {
                    return Ok(Some(val.clamp(-1.0, 1.0).asin().to_degrees()));
                }
                return Ok(Some(val.to_radians().sin()));
            }
            Ok(Some(0.0))
        }
        // Cos (idx 541, 実行ハンドラ FUN_00530030): Sin と同じ第2引数仕様。
        // 逆時は acos して度数法で返す (入力は [-1,1] にクランプ)。
        "cos" => {
            if !args.is_empty() {
                let val = vm.eval_ast_expr(&args[0], subject)?;
                let inverse = args.len() >= 2 && vm.eval_ast_expr(&args[1], subject)? != 0.0;
                if inverse {
                    return Ok(Some(val.clamp(-1.0, 1.0).acos().to_degrees()));
                }
                return Ok(Some(val.to_radians().cos()));
            }
            Ok(Some(1.0))
        }
        // Tan (idx 542, 実行ハンドラ FUN_00530100): Sin と同じ第2引数仕様。
        // 逆時は atan して度数法で返す (クランプ無し)。
        "tan" => {
            if !args.is_empty() {
                let val = vm.eval_ast_expr(&args[0], subject)?;
                let inverse = args.len() >= 2 && vm.eval_ast_expr(&args[1], subject)? != 0.0;
                if inverse {
                    return Ok(Some(val.atan().to_degrees()));
                }
                return Ok(Some(val.to_radians().tan()));
            }
            Ok(Some(0.0))
        }
        // asin [x]
        // 非正典・シーム: ScriptFunction テーブル (exe 0xF54B78, 568 件) に asin という
        // 独立コマンドは存在しない。逆三角関数は Sin/Cos/Tan の第2引数で表すのが正典
        // (FUN_0052ff60 等)。本分岐は移植側の便宜エイリアスとして残す未同定シーム。
        "asin" => {
            if !args.is_empty() {
                let val = vm.eval_ast_expr(&args[0], subject)?;
                let clamped = val.clamp(-1.0, 1.0);
                return Ok(Some(clamped.asin().to_degrees()));
            }
            Ok(Some(0.0))
        }
        // acos [x]
        // 非正典・シーム: asin と同じく独立コマンドとしては正典テーブルに無い。
        // 正典の逆余弦は Cos の第2引数 (FUN_00530030)。
        "acos" => {
            if !args.is_empty() {
                let val = vm.eval_ast_expr(&args[0], subject)?;
                let clamped = val.clamp(-1.0, 1.0);
                return Ok(Some(clamped.acos().to_degrees()));
            }
            Ok(Some(0.0))
        }
        // atan [x]
        // 非正典・シーム: asin と同じく独立コマンドとしては正典テーブルに無い。
        // 正典の逆正接は Tan の第2引数 (FUN_00530100)。
        "atan" => {
            if !args.is_empty() {
                let val = vm.eval_ast_expr(&args[0], subject)?;
                return Ok(Some(val.atan().to_degrees()));
            }
            Ok(Some(0.0))
        }
        // Sqrt (idx 543, 実行ハンドラ FUN_005301a0): *result = sqrtf(value) のみ。
        // 負数ガードは原典に無い (sqrtf(負数) = NaN が正典の結果)。
        // 旧実装の「負数なら 0」は発明のため削除した。
        "sqrt" => {
            if !args.is_empty() {
                let val = vm.eval_ast_expr(&args[0], subject)?;
                return Ok(Some(val.sqrt()));
            }
            Ok(Some(0.0))
        }
        // floor [x]
        // 非正典・シーム: ScriptFunction テーブルに floor は存在しない (未同定シーム)。
        "floor" => {
            if !args.is_empty() {
                let val = vm.eval_ast_expr(&args[0], subject)?;
                return Ok(Some(val.floor()));
            }
            Ok(Some(0.0))
        }
        // ceil [x]
        // 非正典・シーム: ScriptFunction テーブルに ceil は存在しない (未同定シーム)。
        "ceil" => {
            if !args.is_empty() {
                let val = vm.eval_ast_expr(&args[0], subject)?;
                return Ok(Some(val.ceil()));
            }
            Ok(Some(0.0))
        }
        // round [x]
        // 非正典・シーム: ScriptFunction テーブルに round は存在しない (未同定シーム)。
        "round" => {
            if !args.is_empty() {
                let val = vm.eval_ast_expr(&args[0], subject)?;
                return Ok(Some(val.round()));
            }
            Ok(Some(0.0))
        }
        // Log (idx 544, 実行ハンドラ FUN_00530200): 引数 = (Float, Float 任意=底)。
        // 底の既定値は exe データ DAT_00dd75b0 = e (2.7182817…)。
        // 計算は logf(value)/logf(base)、底が 1 の場合のみ結果 0。定義域ガードは
        // 原典に無い (logf(0) = -inf, logf(負数) = NaN が正典の結果)。
        // 旧実装は底引数を無視し、val<=0 で 0 を返す発明ガードがあったため修正した。
        // "ln" は正典テーブルに無いエイリアス (シーム): 底既定の Log と同一結果。
        "log" | "ln" => {
            if !args.is_empty() {
                let val = vm.eval_ast_expr(&args[0], subject)?;
                let base = if args.len() >= 2 {
                    vm.eval_ast_expr(&args[1], subject)?
                } else {
                    std::f32::consts::E
                };
                if base == 1.0 {
                    return Ok(Some(0.0));
                }
                return Ok(Some(val.ln() / base.ln()));
            }
            Ok(Some(0.0))
        }
        // exp [x]
        // 非正典・シーム: ScriptFunction テーブルに exp は存在しない (未同定シーム)。
        // 指数は Log の逆演算としても正典には用意されていない。
        "exp" => {
            if !args.is_empty() {
                let val = vm.eval_ast_expr(&args[0], subject)?;
                return Ok(Some(val.exp()));
            }
            Ok(Some(1.0))
        }
        // GetDaysPassed
        // 非正典・シーム: ScriptFunction テーブルに GetDaysPassed は存在しない
        // (未同定シーム)。経過日数は GameDaysPassed GLOB を GetGlobalValue で読むのが正典経路。
        "getdayspassed" => {
            let days = vm.globals.get("gamedayspassed").copied().unwrap_or(1.0);
            Ok(Some(days))
        }
        // IsTimePassing (idx 265, 実行ハンドラ 0x0052ae70 → 本体 FUN_00512690):
        // 本体はプレイヤー状態 DAT_0107a104 の FUN_0076c8e0() が真なら 1.0 を返す。
        // 未同定・シーム: VM に対応する時間経過状態が無いため現状は常時 0.0 の
        // プレースホルダ (睡眠・待機中でも 0 を返す点で正典と相違)。
        "istimepassing" => Ok(Some(0.0)),
        // GetTimeSinceActivated
        // 非正典・シーム: ScriptFunction テーブルに GetTimeSinceActivated は
        // 存在しない (未同定シーム)。
        "gettimesinceactivated" => Ok(Some(0.0)),
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_math_opcodes() {
        let mut vm = ScriptVm::new();

        // abs
        assert_eq!(
            execute("abs", &[Expr::Number(-42.5)], None, &mut vm).unwrap(),
            Some(42.5)
        );
        assert_eq!(
            execute("abs", &[Expr::Number(10.0)], None, &mut vm).unwrap(),
            Some(10.0)
        );

        // sin / cos / tan
        let sin_val = execute("sin", &[Expr::Number(90.0)], None, &mut vm)
            .unwrap()
            .unwrap();
        assert!((sin_val - 1.0).abs() < 1e-5);
        let cos_val = execute("cos", &[Expr::Number(0.0)], None, &mut vm)
            .unwrap()
            .unwrap();
        assert!((cos_val - 1.0).abs() < 1e-5);
        let tan_val = execute("tan", &[Expr::Number(45.0)], None, &mut vm)
            .unwrap()
            .unwrap();
        assert!((tan_val - 1.0).abs() < 1e-4);

        // asin / acos / atan
        let asin_val = execute("asin", &[Expr::Number(1.0)], None, &mut vm)
            .unwrap()
            .unwrap();
        assert!((asin_val - 90.0).abs() < 1e-4);
        let acos_val = execute("acos", &[Expr::Number(1.0)], None, &mut vm)
            .unwrap()
            .unwrap();
        assert!(acos_val.abs() < 1e-4);
        let atan_val = execute("atan", &[Expr::Number(1.0)], None, &mut vm)
            .unwrap()
            .unwrap();
        assert!((atan_val - 45.0).abs() < 1e-4);

        // sqrt / floor / ceil / round
        assert_eq!(
            execute("sqrt", &[Expr::Number(16.0)], None, &mut vm).unwrap(),
            Some(4.0)
        );
        assert_eq!(
            execute("floor", &[Expr::Number(3.7)], None, &mut vm).unwrap(),
            Some(3.0)
        );
        assert_eq!(
            execute("ceil", &[Expr::Number(3.2)], None, &mut vm).unwrap(),
            Some(4.0)
        );
        assert_eq!(
            execute("round", &[Expr::Number(3.5)], None, &mut vm).unwrap(),
            Some(4.0)
        );

        // exp / log
        let exp_val = execute("exp", &[Expr::Number(1.0)], None, &mut vm)
            .unwrap()
            .unwrap();
        assert!((exp_val - std::f32::consts::E).abs() < 1e-4);
        let log_val = execute("log", &[Expr::Number(std::f32::consts::E)], None, &mut vm)
            .unwrap()
            .unwrap();
        assert!((log_val - 1.0).abs() < 1e-4);

        // 正典照合の回帰 (2026-12-14 再調査): Sin の第2引数 = 逆関数 (FUN_0052ff60)
        let asin_val = execute(
            "sin",
            &[Expr::Number(1.0), Expr::Number(1.0)],
            None,
            &mut vm,
        )
        .unwrap()
        .unwrap();
        assert!((asin_val - 90.0).abs() < 1e-4);
        // Log の第2引数 = 底 (FUN_00530200): log_10(100) = 2
        let log10_val = execute(
            "log",
            &[Expr::Number(100.0), Expr::Number(10.0)],
            None,
            &mut vm,
        )
        .unwrap()
        .unwrap();
        assert!((log10_val - 2.0).abs() < 1e-4);
        // Sqrt は負数ガード無し (FUN_005301a0): sqrtf(負数) = NaN
        let sqrt_neg = execute("sqrt", &[Expr::Number(-4.0)], None, &mut vm)
            .unwrap()
            .unwrap();
        assert!(sqrt_neg.is_nan());
        // GetSecondsPassed は固定値ではなく VM の delta_time (本体 FUN_0050ef00)
        vm.delta_time = 0.05;
        assert_eq!(
            execute("getsecondspassed", &[], None, &mut vm).unwrap(),
            Some(0.05)
        );
        // GetRandomPercent は 0〜99 (本体 FUN_00510a50)
        for _ in 0..16 {
            let p = execute("getrandompercent", &[], None, &mut vm)
                .unwrap()
                .unwrap();
            assert!((0.0..=99.0).contains(&p) && p.fract() == 0.0);
        }

        // days passed / time passing
        vm.globals.insert("gamedayspassed".into(), 5.0);
        assert_eq!(
            execute("getdayspassed", &[], None, &mut vm).unwrap(),
            Some(5.0)
        );
        assert_eq!(
            execute("istimepassing", &[], None, &mut vm).unwrap(),
            Some(0.0)
        );
    }
}
