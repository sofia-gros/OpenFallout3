//! # アイテム・インベントリ関連スクリプト関数
//! 参照元: references/openmw/components/esm4/script.hpp
//!
//! 再調査 (2026-12-14, reinv-parts/part-item-magic.md): 正典は
//! Fallout3.exe v1.7.0.3 逆コンパイル f3blk_00520000_o2.cpp。
//! AddItem = FUN_00530c50 (canon 47868-48004) / 第2形 FUN_00537ef0
//! (canon 23377-23617), EquipItem = FUN_0053cf40 (canon 35858-36366),
//! UnequipItem = FUN_0053d170 (canon 35366-35857)。
//! 固定値フォールバックは発明値として廃止し、未同定箇所は
//! 「未同定・シーム」と明記して 0.0 を返す。

use crate::parser::Expr;
use crate::vm::{ScriptError, ScriptVm};
use fo3_esm::FormId;

pub fn execute(
    cmd: &str,
    args: &[Expr],
    subject: Option<FormId>,
    vm: &mut ScriptVm,
) -> Result<Option<f32>, ScriptError> {
    let get_form_id = |expr: &Expr| -> Result<FormId, ScriptError> {
        match expr {
            Expr::Number(n) => Ok(FormId(*n as u32)),
            Expr::Variable(v) => vm.resolve_form_id(v),
            _ => Err(ScriptError::InvalidArguments("Expected FormId".to_string())),
        }
    };

    match cmd {
        // AddItem [ItemID] [Count]
        "additem" => {
            let target = subject.unwrap_or(FormId(0x14));
            if args.len() >= 2 {
                let item_id = get_form_id(&args[0])?;
                let count = vm.eval_ast_expr(&args[1], subject)? as u32;
                if target == FormId(0x14) {
                    vm.add_item(item_id, count);
                }
            }
            Ok(Some(0.0))
        }
        // RemoveItem [ItemID] [Count]
        "removeitem" => {
            let target = subject.unwrap_or(FormId(0x14));
            if args.len() >= 2 {
                let item_id = get_form_id(&args[0])?;
                let count = vm.eval_ast_expr(&args[1], subject)? as u32;
                if target == FormId(0x14) {
                    let current = vm.get_item_count(item_id);
                    if current > count {
                        vm.inventory.insert(item_id, current - count);
                    } else {
                        vm.inventory.remove(&item_id);
                    }
                }
            }
            Ok(Some(0.0))
        }
        // FUN_GetItemCount = 47
        // GetItemCount [ItemID]
        "getitemcount" => {
            let target = subject.unwrap_or(FormId(0x14));
            if !args.is_empty() {
                let item_id = get_form_id(&args[0])?;
                if target == FormId(0x14) {
                    return Ok(Some(vm.get_item_count(item_id) as f32));
                }
            }
            Ok(Some(0.0))
        }
        // FUN_GetGold = 48
        // GetGold (Fallout 3 では 0x0000000F キャップ)
        "getgold" => {
            let target = subject.unwrap_or(FormId(0x14));
            if target == FormId(0x14) {
                let caps_id = FormId(0x0000000F);
                return Ok(Some(vm.get_item_count(caps_id) as f32));
            }
            Ok(Some(0.0))
        }
        // EquipItem [ItemID]
        // 範囲外・要別レーン: 正典 FUN_0053cf40 は実装備処理 (通知/更新含む)。現在は println のみで装備状態を持たない (vm.rs/エンジン側)。
        "equipitem" => {
            if !args.is_empty() {
                let item_id = get_form_id(&args[0])?;
                let target = subject.unwrap_or(FormId(0x14));
                // 正典 FUN_0053cf40 はアクターの装備状態を変更する。
                // VM 内ストア (ScriptVm::equipped_items) へ記録し、
                // GetEquipped が同じ状態を読む (TEXTPATH-CENSUS-REPORT:
                // 旧実装は println のみで GetEquipped と不整合だった)。
                // エンジン側の見た目への反映は装備イベント経路の範囲。
                vm.equip_item(target, item_id);
                println!(
                    "[Script] EquipItem: Target {:?}, Item {:?}",
                    target, item_id
                );
            }
            Ok(Some(0.0))
        }
        // UnequipItem [ItemID]
        // 正典 FUN_0053d170 は実解除処理。VM 内ストアから除去する。
        "unequipitem" => {
            if !args.is_empty() {
                let item_id = get_form_id(&args[0])?;
                let target = subject.unwrap_or(FormId(0x14));
                vm.unequip_item(target, item_id);
                println!(
                    "[Script] UnequipItem: Target {:?}, Item {:?}",
                    target, item_id
                );
            }
            Ok(Some(0.0))
        }
        // FUN_GetEquipped = 182
        // GetEquipped [ItemID]
        // 参照元: references/openmw/components/esm4/script.hpp:176
        "getequipped" => {
            if !args.is_empty() {
                let item_id = get_form_id(&args[0])?;
                let target = subject.unwrap_or(FormId(0x14));
                // 相違 (修正済み): 所持 != 装備。正典の装備は EquipItem
                // FUN_0053cf40 がアクターの装備状態を変更する独立した
                // 状態であり、所持数からは導けない。VM 内ストア
                // (ScriptVm::equipped_items) を新設したため、EquipItem /
                // UnequipItem と同じ実体を読むようになった
                // (TEXTPATH-CENSUS-REPORT)。
                return Ok(Some(if vm.is_equipped(target, item_id) {
                    1.0
                } else {
                    0.0
                }));
            }
            Ok(Some(0.0))
        }
        // Drop [ItemID] [Count]
        "drop" => {
            let target = subject.unwrap_or(FormId(0x14));
            if args.len() >= 2 {
                let item_id = get_form_id(&args[0])?;
                let count = vm.eval_ast_expr(&args[1], subject)? as u32;
                if target == FormId(0x14) {
                    let current = vm.get_item_count(item_id);
                    if current > count {
                        vm.inventory.insert(item_id, current - count);
                    } else {
                        vm.inventory.remove(&item_id);
                    }
                }
            }
            Ok(Some(0.0))
        }
        // RemoveAllItems
        // 相違・範囲外: 正典は subject から (任意の移送先 ref へ) 全アイテムを移す。VM は単一インベントリしか無く移送先を表現できない。
        "removeallitems" => {
            let _target = subject.unwrap_or(FormId(0x14));
            vm.inventory.clear();
            Ok(Some(0.0))
        }
        // AddItemHealthPercent [ItemID] [Count] [HealthPercent]
        // 相違・範囲外: 正典 FUN_00537ef0 は condition (耐久%) をアイテムに適用して届ける。VM のインベントリは個数しか持たず耐久を保持できない (vm.rs)。現在は耐久引数を破棄している。
        "additemhealthpercent" => {
            let target = subject.unwrap_or(FormId(0x14));
            if args.len() >= 3 {
                let item_id = get_form_id(&args[0])?;
                let count = vm.eval_ast_expr(&args[1], subject)? as u32;
                let health_percent = vm.eval_ast_expr(&args[2], subject)?;
                if target == FormId(0x14) {
                    vm.add_item(item_id, count);
                    println!("[Script] AddItemHealthPercent: Target {:?}, Item {:?}, Count {}, HealthPercent {}", target, item_id, count, health_percent);
                }
            }
            Ok(Some(0.0))
        }
        // DropMe
        // 実行中アイテム自身をインベントリからドロップ
        // 範囲外・要別レーン: 正典は実行中アイテムを世界へドロップする。世界配置はエンジン側で、現在は println のみ。
        "dropme" => {
            println!("[Script] DropMe executed for subject {:?}", subject);
            Ok(Some(0.0))
        }
        // FUN_GetIsUsedItem = 246
        // GetIsUsedItem [ItemID]
        // 参照元: references/openmw/components/esm4/script.hpp:200
        // 未同定・シーム: 使用中アイテムの状態は VM に無く、正典の個別対応物も未同定。
        "getisuseditem" => {
            if !args.is_empty() {
                let _item_id = get_form_id(&args[0])?;
                // フォールバック: 未使用判定 0.0
                return Ok(Some(0.0));
            }
            Ok(Some(0.0))
        }
        // FUN_GetIsUsedItemType = 247
        // GetIsUsedItemType [ItemType]
        // 参照元: references/openmw/components/esm4/script.hpp:201
        // 未同定・シーム: 同上 (使用中アイテム種別)。
        "getisuseditemtype" => {
            if !args.is_empty() {
                let _item_type = vm.eval_ast_expr(&args[0], subject)? as u32;
                return Ok(Some(0.0));
            }
            Ok(Some(0.0))
        }
        // FUN_GetUsedItemLevel = 258
        // GetUsedItemLevel
        // 参照元: references/openmw/components/esm4/script.hpp:204
        "getuseditemlevel" => {
            // 相違 (修正済み): 旧実装の固定 1.0 は発明値。正典対応物は
            // 未同定・シーム (使用中アイテムの状態は VM に無い)。
            Ok(Some(0.0))
        }
        // FUN_GetUsedItemActivate = 259
        // GetUsedItemActivate
        // 参照元: references/openmw/components/esm4/script.hpp:205
        // 未同定・シーム: 使用中アイテムの起動状態は VM に無い。
        "getuseditemactivate" => Ok(Some(0.0)),
        // FUN_GetIsUsedItemEquipType = 480
        // GetIsUsedItemEquipType [EquipType]
        // 参照元: references/openmw/components/esm4/script.hpp:283
        // 未同定・シーム: 使用中アイテムの装備種別状態は VM に無い。
        "getisuseditemequiptype" => {
            if !args.is_empty() {
                let _equip_type = vm.eval_ast_expr(&args[0], subject)? as u32;
                return Ok(Some(0.0));
            }
            Ok(Some(0.0))
        }
        // FUN_GetWeaponHealthPerc = 500
        // GetWeaponHealthPerc
        // 参照元: references/openmw/components/esm4/script.hpp:288
        "getweaponhealthperc" => {
            // 相違 (修正済み): 旧実装の固定 100.0 は発明値。装備武器の
            // 耐久は VM に無く、正典の個別対応物も未同定・シーム。
            Ok(Some(0.0))
        }
        // SetWeaponHealthPerc [Percent]
        // 範囲外・要別レーン: 正典の武器耐久変更 (FUN_005381d0 系、武器の repair/damage) に相当する実処理は装備武器状態 (VM に無い) が必要。現在は println のみ。
        "setweaponhealthperc" => {
            if !args.is_empty() {
                let health_perc = vm.eval_ast_expr(&args[0], subject)?;
                let target = subject.unwrap_or(FormId(0x14));
                println!(
                    "[Script] SetWeaponHealthPerc: Target {:?}, Perc {}",
                    target, health_perc
                );
            }
            Ok(Some(0.0))
        }
        // FUN_IsWeaponInList = 399
        // IsWeaponInList [FormListID]
        // 参照元: references/openmw/components/esm4/script.hpp:251
        // 未同定・シーム: 装備武器と FormList の照合には装備状態とリスト実データが必要で VM に無い。
        "isweaponinlist" => {
            if !args.is_empty() {
                let _list_id = get_form_id(&args[0])?;
                return Ok(Some(0.0));
            }
            Ok(Some(0.0))
        }
        // FUN_IsWeaponOut = 101
        // IsWeaponOut
        // 参照元: references/openmw/components/esm4/script.hpp:127
        // 未同定・シーム: 抜刀状態はアクター状態 (VM に無い) 依存。固定 0.0 はシーム値。
        "isweaponout" => {
            // 武器を構えているか (0.0 = 納刀, 1.0 = 抜刀)
            Ok(Some(0.0))
        }
        // FUN_GetWeaponAnimType = 108
        // GetWeaponAnimType
        // 参照元: references/openmw/components/esm4/script.hpp:132
        // 未同定・シーム: 装備武器のアニメ種別は装備状態 (VM に無い) 依存。
        "getweaponanimtype" => {
            // 武器アニメーションタイプ (0 = HandToHand, 1 = OneHandMelee 等)
            Ok(Some(0.0))
        }
        // FUN_IsWeaponSkillType = 109
        // IsWeaponSkillType [SkillID]
        // 参照元: references/openmw/components/esm4/script.hpp:133
        // 未同定・シーム: 装備武器のスキル種別は装備状態 (VM に無い) 依存。
        "isweaponskilltype" => {
            if !args.is_empty() {
                let _skill_id = vm.eval_ast_expr(&args[0], subject)? as u32;
                return Ok(Some(0.0));
            }
            Ok(Some(0.0))
        }
        // FUN_IsInList = 372
        // IsInList [FormListID]
        // 参照元: references/openmw/components/esm4/script.hpp:245
        // 未同定・シーム: FormList 実データへの照合経路が VM に無い。
        "isinlist" => {
            if !args.is_empty() {
                let _list_id = get_form_id(&args[0])?;
                return Ok(Some(0.0));
            }
            Ok(Some(0.0))
        }
        // FUN_GetHasNote = 382
        // GetHasNote [NoteID]
        // 参照元: references/openmw/components/esm4/script.hpp:246
        "gethasnote" => {
            if !args.is_empty() {
                let note_id = get_form_id(&args[0])?;
                let target = subject.unwrap_or(FormId(0x14));
                if target == FormId(0x14) {
                    let count = vm.get_item_count(note_id);
                    return Ok(Some(if count > 0 { 1.0 } else { 0.0 }));
                }
            }
            Ok(Some(0.0))
        }
        // AddNote [NoteID]
        "addnote" => {
            if !args.is_empty() {
                let note_id = get_form_id(&args[0])?;
                let target = subject.unwrap_or(FormId(0x14));
                if target == FormId(0x14) {
                    vm.add_item(note_id, 1);
                }
                println!("[Script] AddNote: Target {:?}, Note {:?}", target, note_id);
            }
            Ok(Some(0.0))
        }
        // RemoveNote [NoteID]
        "removenote" => {
            if !args.is_empty() {
                let note_id = get_form_id(&args[0])?;
                let target = subject.unwrap_or(FormId(0x14));
                if target == FormId(0x14) {
                    vm.inventory.remove(&note_id);
                }
                println!(
                    "[Script] RemoveNote: Target {:?}, Note {:?}",
                    target, note_id
                );
            }
            Ok(Some(0.0))
        }
        // FUN_GetAmountSoldStolen = 190
        // GetAmountSoldStolen
        // 参照元: references/openmw/components/esm4/script.hpp:178
        // 未同定・シーム: 売買/盗品の累計状態は VM に無く、正典の個別対応物も未同定。固定 0.0 は「未実装」を表すシーム値。
        "getamountsoldstolen" => Ok(Some(0.0)),
        // FUN_GetBarterGold = 264
        // GetBarterGold
        // 参照元: references/openmw/components/esm4/script.hpp:206
        "getbartergold" => {
            // 相違 (修正済み): 旧実装の固定 500.0 は発明値 (stats.rs の
            // ModBarterGold は初期値 100.0 とする等、ファイル間で不整合
            // だった)。商人所持金は VM に無く未同定・シーム。
            Ok(Some(0.0))
        }
        // FUN_GetClothingValue = 41
        // GetClothingValue
        // 参照元: references/openmw/components/esm4/script.hpp:88
        // 相違 (修正済み): 旧実装の固定 10.0 は発明値。装備中衣類の
        // 価値は装備状態 (VM に無い) 依存で未同定・シーム。
        "getclothingvalue" => Ok(Some(0.0)),
        // FUN_GetArmorRating = 81
        // GetArmorRating
        // 参照元: references/openmw/components/esm4/script.hpp:122
        // 未同定・シーム (範囲外要因含む): 装甲値は装備中防具から導出されるが装備状態が VM に無い。
        "getarmorrating" => Ok(Some(0.0)),
        // FUN_GetArmorRatingUpperBody = 274
        // GetArmorRatingUpperBody
        // 参照元: references/openmw/components/esm4/script.hpp:210
        // 未同定・シーム (範囲外要因含む): 上半身装甲値は装備状態 (VM に無い) 依存。
        "getarmorratingupperbody" => Ok(Some(0.0)),
        // ShowRepairMenu
        // 範囲外・要別レーン: 修理メニュー表示は UI/エンジン側。現在は println のみ。
        "showrepairmenu" => {
            let target = subject.unwrap_or(FormId(0x14));
            println!("[Script] ShowRepairMenu: Target {:?}", target);
            Ok(Some(0.0))
        }
        // ShowBarterMenu
        // 範囲外・要別レーン: 取引メニュー表示は UI/エンジン側。現在は println のみ。
        "showbartermenu" => {
            let target = subject.unwrap_or(FormId(0x14));
            println!("[Script] ShowBarterMenu: Target {:?}", target);
            Ok(Some(0.0))
        }
        // DamageObject [DamageAmount]
        // 範囲外・要別レーン: 対象オブジェクトの耐久/HP への実ダメージはエンジン側状態が必要。現在は println のみ。
        "damageobject" => {
            if !args.is_empty() {
                let damage = vm.eval_ast_expr(&args[0], subject)?;
                println!(
                    "[Script] DamageObject: Subject {:?}, Damage {}",
                    subject, damage
                );
            }
            Ok(Some(0.0))
        }
        // DuplicateAllItems [TargetRef]
        // 範囲外・要別レーン: 実コピーは移送先コンテナ (VM に無い) が必要。現在は println のみ。
        "duplicateallitems" => {
            if !args.is_empty() {
                let dest_id = get_form_id(&args[0])?;
                let src_id = subject.unwrap_or(FormId(0x14));
                println!(
                    "[Script] DuplicateAllItems: From {:?} To {:?}",
                    src_id, dest_id
                );
            }
            Ok(Some(0.0))
        }
        // GetInv
        "getinv" => {
            let target = subject.unwrap_or(FormId(0x14));
            println!(
                "[Script] GetInv: Target {:?}, ItemCount: {}",
                target,
                vm.inventory.len()
            );
            for (item_id, count) in &vm.inventory {
                println!("  Item {:08X}: Count {}", item_id.0, count);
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
    fn test_item_opcodes() {
        let mut vm = ScriptVm::new();
        let player = FormId(0x14);
        let stimpak = FormId(0x00015169);
        let caps = FormId(0x0000000F);

        // AddItem & GetItemCount
        execute(
            "additem",
            &[Expr::Number(stimpak.0 as f32), Expr::Number(5.0)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute(
                "getitemcount",
                &[Expr::Number(stimpak.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(5.0)
        );

        // AddItemHealthPercent
        let pistol = FormId(0x0000434F);
        execute(
            "additemhealthpercent",
            &[
                Expr::Number(pistol.0 as f32),
                Expr::Number(1.0),
                Expr::Number(85.0),
            ],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute(
                "getitemcount",
                &[Expr::Number(pistol.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(1.0)
        );

        // GetGold
        execute(
            "additem",
            &[Expr::Number(caps.0 as f32), Expr::Number(150.0)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute("getgold", &[], Some(player), &mut vm).unwrap(),
            Some(150.0)
        );

        // EquipItem & GetEquipped
        execute(
            "equipitem",
            &[Expr::Number(pistol.0 as f32)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute(
                "getequipped",
                &[Expr::Number(pistol.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            // VM 内装備ストア新設により EquipItem の結果をそのまま読む
            // (旧期待値 0.0 は「装備状態が VM に無い」シーム時代のもの)。
            Some(1.0)
        );
        // UnequipItem で装備が外れる
        execute(
            "unequipitem",
            &[Expr::Number(pistol.0 as f32)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute(
                "getequipped",
                &[Expr::Number(pistol.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(0.0)
        );

        // RemoveItem
        execute(
            "removeitem",
            &[Expr::Number(stimpak.0 as f32), Expr::Number(2.0)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute(
                "getitemcount",
                &[Expr::Number(stimpak.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(3.0)
        );

        // AddNote & GetHasNote & RemoveNote
        let note = FormId(0x0002A123);
        assert_eq!(
            execute(
                "gethasnote",
                &[Expr::Number(note.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(0.0)
        );
        execute(
            "addnote",
            &[Expr::Number(note.0 as f32)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute(
                "gethasnote",
                &[Expr::Number(note.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(1.0)
        );
        execute(
            "removenote",
            &[Expr::Number(note.0 as f32)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute(
                "gethasnote",
                &[Expr::Number(note.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(0.0)
        );

        // Conditions & Getters
        assert_eq!(
            execute("getweaponhealthperc", &[], Some(player), &mut vm).unwrap(),
            Some(0.0) // 未同定・シーム
        );
        assert_eq!(
            execute("getbartergold", &[], Some(player), &mut vm).unwrap(),
            Some(0.0) // 未同定・シーム
        );
        assert_eq!(
            execute("getuseditemlevel", &[], Some(player), &mut vm).unwrap(),
            Some(0.0) // 未同定・シーム
        );

        // Drop & RemoveAllItems
        execute(
            "drop",
            &[Expr::Number(stimpak.0 as f32), Expr::Number(1.0)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute(
                "getitemcount",
                &[Expr::Number(stimpak.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(2.0)
        );
        execute("dropme", &[], Some(stimpak), &mut vm).unwrap();
        execute("removeallitems", &[], Some(player), &mut vm).unwrap();
        assert_eq!(
            execute(
                "getitemcount",
                &[Expr::Number(stimpak.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(0.0)
        );
    }
}
