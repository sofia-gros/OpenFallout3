//! # 魔法・Perk・スペル・効果関連スクリプト関数
//! 参照元: references/openmw/components/esm4/script.hpp:214, 223, 449
//!
//! 再調査 (2026-12-14, reinv-parts/part-item-magic.md): 正典は
//! Fallout3.exe v1.7.0.3 逆コンパイル f3blk_00520000_o2.cpp。
//! AddSpell = FUN_0053bcb0 (canon 38644-38784, アクターへの実追加・
//! 成功時 result=1.0・プレイヤー通知), Cast = FUN_0052f850
//! (canon 54392-54635, 対象プロセスへの適用)。
//! Perk/Spell の vm.locals キー保存はアクター実状態ではなく範囲外
//! (vm.rs に Perk/効果リストが無い)。固定値フォールバックは廃止し、
//! 未同定箇所は「未同定・シーム」と明記する。

use crate::parser::Expr;
use crate::vm::{ScriptError, ScriptVm};
use fo3_esm::FormId;

pub fn execute(
    cmd: &str,
    args: &[Expr],
    subject: Option<FormId>,
    vm: &mut ScriptVm,
) -> Result<Option<f32>, ScriptError> {
    let target = subject.unwrap_or(FormId(0x14));

    let get_form_id = |expr: &Expr| -> Result<FormId, ScriptError> {
        match expr {
            Expr::Number(n) => Ok(FormId(*n as u32)),
            Expr::Variable(v) => vm.resolve_form_id(v),
            _ => Err(ScriptError::InvalidArguments("Expected FormId".to_string())),
        }
    };

    match cmd {
        // FUN_HasPerk = 449
        // HasPerk [PerkFormID]
        // 範囲外・要別レーン: 正典はアクターの Perk リストを引く。vm.locals キーは実 Perk 状態ではなく、VM (vm.rs) に Perk リストが無いのが根本原因。
        "hasperk" => {
            if !args.is_empty() {
                let perk_id = get_form_id(&args[0])?;
                let key = format!("{:08X}.perk.{:08X}", target.0, perk_id.0);
                let has = vm.locals.get(&key).copied().unwrap_or(0.0) != 0.0;
                return Ok(Some(if has { 1.0 } else { 0.0 }));
            }
            Ok(Some(0.0))
        }
        // AddPerk [PerkFormID]
        // 範囲外・要別レーン: 正典はアクターへ実 Perk を追加する。現在は vm.locals への仮保存のみ (vm.rs に Perk リスト無し)。
        "addperk" => {
            if !args.is_empty() {
                let perk_id = get_form_id(&args[0])?;
                let key = format!("{:08X}.perk.{:08X}", target.0, perk_id.0);
                vm.locals.insert(key, 1.0);
                println!("[Script] AddPerk: Target {:?}, Perk {:?}", target, perk_id);
            }
            Ok(Some(0.0))
        }
        // RemovePerk [PerkFormID]
        // 範囲外・要別レーン: 同上 (実 Perk 除去はアクター状態が必要)。
        "removeperk" => {
            if !args.is_empty() {
                let perk_id = get_form_id(&args[0])?;
                let key = format!("{:08X}.perk.{:08X}", target.0, perk_id.0);
                vm.locals.remove(&key);
                println!(
                    "[Script] RemovePerk: Target {:?}, Perk {:?}",
                    target, perk_id
                );
            }
            Ok(Some(0.0))
        }
        // AddSpell [SpellFormID]
        // 相違・範囲外: 正典 FUN_0053bcb0 はアクターへの実追加で成功時 result=1.0 とプレイヤー通知を行う。現在は vm.locals 仮保存で戻り値も常に 0.0。実スペルリストは vm.rs/エンジン側。
        "addspell" => {
            if !args.is_empty() {
                let spell_id = get_form_id(&args[0])?;
                let key = format!("{:08X}.spell.{:08X}", target.0, spell_id.0);
                vm.locals.insert(key, 1.0);
                println!(
                    "[Script] AddSpell: Target {:?}, Spell {:?}",
                    target, spell_id
                );
            }
            Ok(Some(0.0))
        }
        // RemoveSpell [SpellFormID]
        // 範囲外・要別レーン: 実スペルリスト (VM に無い) からの除去が必要。現在は仮保存キーの削除のみ。
        "removespell" => {
            if !args.is_empty() {
                let spell_id = get_form_id(&args[0])?;
                let key = format!("{:08X}.spell.{:08X}", target.0, spell_id.0);
                vm.locals.remove(&key);
                println!(
                    "[Script] RemoveSpell: Target {:?}, Spell {:?}",
                    target, spell_id
                );
            }
            Ok(Some(0.0))
        }
        // FUN_IsSpellTarget = 223
        // IsSpellTarget [SpellFormID]
        "isspelltarget" => {
            // 相違 (修正済み): 旧実装は「そのスペルを所持しているか」
            // (AddSpell の locals 保存) で判定していたが、正典の
            // IsSpellTarget は対象がそのスペル効果を受けているかの
            // 判定であり所持とは別概念。効果の実状態は VM に無く
            // 範囲外のため、所持との混同を廃止し未同定・シーム 0.0。
            if !args.is_empty() {
                let _spell_id = get_form_id(&args[0])?;
                return Ok(Some(0.0));
            }
            Ok(Some(0.0))
        }
        // FUN_HasMagicEffect = 214
        // HasMagicEffect [EffectArchType/Code]
        // 参照元: references/openmw/components/esm4/script.hpp:185
        // 未同定・シーム: 適用中効果の実状態は VM に無く、正典の個別対応物も未同定。固定 0.0 はシーム値。
        "hasmagiceffect" => {
            if !args.is_empty() {
                let _effect_id = get_form_id(&args[0])?;
                // フォールバック: 魔法効果未適用 0.0
                return Ok(Some(0.0));
            }
            Ok(Some(0.0))
        }
        // Cast [SpellID] [TargetRef]
        // 参照元: GECK command: Cast
        // 相違・範囲外: 正典 FUN_0052f850 は対象アクターのプロセスへ効果を適用する。現在は println のみで何も発動しない (エンジン側プロセスが必要)。
        "cast" => {
            if !args.is_empty() {
                let spell_id = get_form_id(&args[0])?;
                let cast_target = if args.len() >= 2 {
                    get_form_id(&args[1]).ok()
                } else {
                    None
                };
                let caster = subject.unwrap_or(FormId(0x14));
                println!(
                    "[Script] Cast: Caster {:?}, Spell {:?}, Target {:?}",
                    caster, spell_id, cast_target
                );
            }
            Ok(Some(0.0))
        }
        // Dispel [SpellID]
        // 参照元: GECK command: Dispel
        // 相違・範囲外: 正典の Dispel は「適用中の効果」を解くもので、所持スペルの削除ではない。効果の実状態は VM に無い。現在は仮保存キーを消すだけ。
        "dispel" => {
            if !args.is_empty() {
                let spell_id = get_form_id(&args[0])?;
                let key = format!("{:08X}.spell.{:08X}", target.0, spell_id.0);
                vm.locals.remove(&key);
                println!("[Script] Dispel: Target {:?}, Spell {:?}", target, spell_id);
            }
            Ok(Some(0.0))
        }
        // DispelAllSpells
        // 参照元: GECK command: DispelAllSpells
        // 相違・範囲外: 同上 (全効果解除)。加えて removespells を DispelAllSpells の別名として同一視している点も正典未確認。
        "dispelallspells" | "removespells" => {
            let prefix = format!("{:08X}.spell.", target.0);
            let keys_to_remove: Vec<String> = vm
                .locals
                .keys()
                .filter(|k| k.starts_with(&prefix))
                .cloned()
                .collect();
            for k in keys_to_remove {
                vm.locals.remove(&k);
            }
            println!("[Script] DispelAllSpells: Target {:?}", target);
            Ok(Some(0.0))
        }
        // FUN_GetSpellUsageNum = 555
        // GetSpellUsageNum [SpellID]
        // 参照元: references/openmw/components/esm4/script.hpp:307
        // 未同定・シーム: スペル使用回数の実状態は VM に無い。固定 0.0 はシーム値。
        "getspellusage" | "getspellusagenum" => {
            if !args.is_empty() {
                let _spell_id = get_form_id(&args[0])?;
                return Ok(Some(0.0));
            }
            Ok(Some(0.0))
        }
        // FUN_GetRadiationLevel = 503
        // GetRadiationLevel
        // 参照元: references/openmw/components/esm4/script.hpp:289
        "getradiationlevel" => {
            let key = format!("{:08X}.rads", target.0);
            let rads = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(rads))
        }
        // FUN_GetDisease = 39
        // GetDisease
        // 参照元: references/openmw/components/esm4/script.hpp:86
        // 未同定・シーム: このキーを書くコードは無く常時 0.0。正典の個別対応物も未同定 (FO3 では病気状態自体が別レーン確認対象)。
        "getdisease" => {
            let key = format!("{:08X}.disease", target.0);
            let disease = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(disease))
        }
        // FUN_GetVampire = 40
        // GetVampire
        // 参照元: references/openmw/components/esm4/script.hpp:87
        // 未同定・シーム: 同上 (キーを書くコード無し、常時 0.0)。
        "getvampire" => {
            let key = format!("{:08X}.vampire", target.0);
            let vampire = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(vampire))
        }
        // FUN_IsInCombat = 289
        // IsInCombat
        // 参照元: references/openmw/components/esm4/script.hpp:219
        // 相違・範囲外: 戦闘状態はアクター/エンジン状態 (VM に無い)。このキーを書く本番コードは無く常時 0.0 だった。
        "isincombat" => {
            let key = format!("{:08X}.in_combat", target.0);
            let in_combat = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(in_combat))
        }
        // FUN_GetIsAlignment = 474
        // GetIsAlignment [AlignmentIndex] (0 = Good, 1 = Neutral, 2 = Evil)
        // 参照元: references/openmw/components/esm4/script.hpp:281
        "getisalignment" => {
            if !args.is_empty() {
                let query_align = vm.eval_ast_expr(&args[0], subject)? as u32;
                let key = format!("{:08X}.alignment", target.0);
                // 相違 (修正済み): 旧実装は未設定時に「中立 (1.0)」を
                // 発明して既定値にしていた。このキーを書くコードは
                // 存在せず常時その発明値で判定されていた。未設定時は
                // 未同定・シームとして一致なし (0.0) を返す。
                let Some(current) = vm.locals.get(&key).copied() else {
                    return Ok(Some(0.0));
                };
                let current_align = current as u32;
                return Ok(Some(if query_align == current_align {
                    1.0
                } else {
                    0.0
                }));
            }
            Ok(Some(0.0))
        }
        // FUN_GetConcussed = 489
        // GetConcussed
        // 参照元: references/openmw/components/esm4/script.hpp:284
        // 相違・範囲外: 脳震盪状態はアクター状態 (VM に無い)。キーを書くコード無し。
        "getconcussed" => {
            let key = format!("{:08X}.concussed", target.0);
            let concussed = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(concussed))
        }
        // FUN_IsInCriticalStage = 531
        // IsInCriticalStage
        // 参照元: references/openmw/components/esm4/script.hpp:303
        // 相違・範囲外: クリティカル段階はアクター状態 (VM に無い)。キーを書くコード無し。
        "isincriticalstage" => {
            let key = format!("{:08X}.critical_stage", target.0);
            let stage = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(stage))
        }
        // FUN_HasLoaded3D = 558
        // HasLoaded3D
        // 参照元: references/openmw/components/esm4/script.hpp:309
        "hasloaded3d" => {
            // 相違 (修正済み): 旧実装の固定 1.0 は発明値。3D ロード状態は
            // エンジン側で、正典の個別対応物も未同定・シーム。
            Ok(Some(0.0))
        }
        // ApplyImageSpaceModifier / imod [ImodID]
        // 参照元: GECK command: ApplyImageSpaceModifier
        "applyimagespacemodifier" | "imod" => {
            if !args.is_empty() {
                let imod_name = match &args[0] {
                    Expr::Variable(v) => v.clone(),
                    Expr::Number(n) => format!("{:08X}", *n as u32),
                    _ => "DefaultImod".to_string(),
                };
                vm.active_imods.push(imod_name.clone());
                println!("[Script] ApplyImageSpaceModifier: {:?}", imod_name);
            }
            Ok(Some(0.0))
        }
        // RemoveImageSpaceModifier / rimod [ImodID]
        // 参照元: GECK command: RemoveImageSpaceModifier
        "removeimagespacemodifier" | "rimod" => {
            if !args.is_empty() {
                let imod_name = match &args[0] {
                    Expr::Variable(v) => v.clone(),
                    Expr::Number(n) => format!("{:08X}", *n as u32),
                    _ => "".to_string(),
                };
                vm.active_imods.retain(|m| m != &imod_name);
                println!("[Script] RemoveImageSpaceModifier: {:?}", imod_name);
            }
            Ok(Some(0.0))
        }
        // FUN_HasFlames = 154
        // HasFlames
        // 参照元: references/openmw/components/esm4/script.hpp:164
        // 相違・範囲外: 炎上状態はアクター状態 (VM に無い)。キーを書くコード無し。
        "hasflames" => {
            let key = format!("{:08X}.has_flames", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_CanHaveFlames = 153
        // CanHaveFlames
        // 参照元: references/openmw/components/esm4/script.hpp:163
        "canhaveflames" => {
            // 相違 (修正済み): 旧実装の固定 1.0 は発明値。炎上可否は
            // 対象の実データ/状態依存で未同定・シーム。
            Ok(Some(0.0))
        }
        // AddPerkRank [PerkFormID] [Rank]
        // 範囲外・要別レーン: Perk ランクの実状態はアクター Perk リスト (vm.rs に無い) が必要。現在は仮保存のみ。
        "addperkrank" => {
            if !args.is_empty() {
                let perk_id = get_form_id(&args[0])?;
                let rank = if args.len() >= 2 {
                    vm.eval_ast_expr(&args[1], subject)?
                } else {
                    1.0
                };
                let key = format!("{:08X}.perk.{:08X}", target.0, perk_id.0);
                vm.locals.insert(key, rank);
                println!(
                    "[Script] AddPerkRank: Target {:?}, Perk {:?}, Rank {}",
                    target, perk_id, rank
                );
            }
            Ok(Some(0.0))
        }
        // GetPerkRank [PerkFormID]
        // 範囲外・要別レーン: 同上 (仮保存の読み戻しのみ)。
        "getperkrank" => {
            if !args.is_empty() {
                let perk_id = get_form_id(&args[0])?;
                let key = format!("{:08X}.perk.{:08X}", target.0, perk_id.0);
                let rank = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(rank));
            }
            Ok(Some(0.0))
        }
        // PlayShader [ShaderID]
        // 範囲外・要別レーン: 正典 FUN_00535100 系はシェーダ効果の実適用 (描画側)。現在は println のみ。
        "playshader" => {
            if !args.is_empty() {
                let shader_id = get_form_id(&args[0])?;
                println!(
                    "[Script] PlayShader: Target {:?}, Shader {:?}",
                    target, shader_id
                );
            }
            Ok(Some(0.0))
        }
        // RemoveShader [ShaderID]
        // 範囲外・要別レーン: シェーダ効果の実除去は描画/アクター効果状態が必要。現在は println のみ。
        "removeshader" => {
            if !args.is_empty() {
                let shader_id = get_form_id(&args[0])?;
                println!(
                    "[Script] RemoveShader: Target {:?}, Shader {:?}",
                    target, shader_id
                );
            }
            Ok(Some(0.0))
        }
        // TriggerHitShader [ShaderID]
        // 範囲外・要別レーン: ヒットシェーダの実発動は描画側。現在は println のみ。
        "triggerhitshader" => {
            if !args.is_empty() {
                let shader_id = get_form_id(&args[0])?;
                println!(
                    "[Script] TriggerHitShader: Target {:?}, Shader {:?}",
                    target, shader_id
                );
            }
            Ok(Some(0.0))
        }
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_magic_opcodes() {
        let mut vm = ScriptVm::new();
        let player = FormId(0x14);
        let spell_id = FormId(0x00012345);
        let perk_id = FormId(0x00094EBF);

        // Spell
        assert_eq!(
            execute(
                "isspelltarget",
                &[Expr::Number(spell_id.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(0.0)
        );
        execute(
            "addspell",
            &[Expr::Number(spell_id.0 as f32)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        // IsSpellTarget は未同定・シーム (所持 != 効果対象) のため 0.0
        assert_eq!(
            execute(
                "isspelltarget",
                &[Expr::Number(spell_id.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(0.0)
        );

        // Cast & Dispel
        execute(
            "cast",
            &[
                Expr::Number(spell_id.0 as f32),
                Expr::Number(player.0 as f32),
            ],
            Some(player),
            &mut vm,
        )
        .unwrap();
        execute(
            "dispel",
            &[Expr::Number(spell_id.0 as f32)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute(
                "isspelltarget",
                &[Expr::Number(spell_id.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(0.0)
        );

        // DispelAllSpells
        execute(
            "addspell",
            &[Expr::Number(spell_id.0 as f32)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        execute("dispelallspells", &[], Some(player), &mut vm).unwrap();
        assert_eq!(
            execute(
                "isspelltarget",
                &[Expr::Number(spell_id.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(0.0)
        );

        // Perk & PerkRank
        assert_eq!(
            execute(
                "hasperk",
                &[Expr::Number(perk_id.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(0.0)
        );
        execute(
            "addperk",
            &[Expr::Number(perk_id.0 as f32)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute(
                "hasperk",
                &[Expr::Number(perk_id.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(1.0)
        );
        execute(
            "addperkrank",
            &[Expr::Number(perk_id.0 as f32), Expr::Number(3.0)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute(
                "getperkrank",
                &[Expr::Number(perk_id.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(3.0)
        );
        execute(
            "removeperk",
            &[Expr::Number(perk_id.0 as f32)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute(
                "hasperk",
                &[Expr::Number(perk_id.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(0.0)
        );

        // ImageSpaceModifier (imod, rimod)
        execute(
            "imod",
            &[Expr::Variable("PipboyImod".into())],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(vm.active_imods, vec!["PipboyImod".to_string()]);
        execute(
            "rimod",
            &[Expr::Variable("PipboyImod".into())],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert!(vm.active_imods.is_empty());

        // Status & Conditions
        assert_eq!(
            execute("hasloaded3d", &[], Some(player), &mut vm).unwrap(),
            Some(0.0) // 未同定・シーム
        );
        assert_eq!(
            execute("canhaveflames", &[], Some(player), &mut vm).unwrap(),
            Some(0.0) // 未同定・シーム
        );
        assert_eq!(
            execute("getradiationlevel", &[], Some(player), &mut vm).unwrap(),
            Some(0.0)
        );
        assert_eq!(
            execute("getdisease", &[], Some(player), &mut vm).unwrap(),
            Some(0.0)
        );
        assert_eq!(
            execute("getvampire", &[], Some(player), &mut vm).unwrap(),
            Some(0.0)
        );
        assert_eq!(
            execute("isincombat", &[], Some(player), &mut vm).unwrap(),
            Some(0.0)
        );
    }
}
