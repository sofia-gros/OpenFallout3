//! # 会話・対話・音声関連スクリプト関数
//! 参照元: references/openmw/components/esm4/script.hpp:50, 123, 141, 172, 435, 436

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
        // Say (idx 51, 実行ハンドラ FUN_00534210): 引数 = (Topic, Integer 任意,
        // Actor Base 任意, Integer 任意, Integer 任意) の 5 個 (ParamInfo 0xF51fa0)。
        // 正典は subject のプロセス経由で発話し、第2・第4・第5引数が発話フラグになる。
        // 未同定・シーム: 現行は Topic のみを say_queue へ積み、残りの引数と
        // 発話プロセス自体 (範囲外の音声/会話エンジン) を扱わない。
        "say" => {
            if !args.is_empty() {
                let topic_str = match &args[0] {
                    Expr::Variable(v) => v.clone(),
                    Expr::Number(n) => format!("{:08X}", *n as u32),
                    _ => "GenericTopic".to_string(),
                };
                vm.push_say(Some(target), topic_str.clone(), None);
                println!("[Script] Say: Speaker {:?}, Topic {}", target, topic_str);
            }
            Ok(Some(0.0))
        }
        // StopLook (idx 93, 実行ハンドラ FUN_005268c0):
        // 正典は対象アクターの現在の視線先をクリアする (state の FUN_00410250(0) 等)。
        // 旧実装は何も消さず、LookAt で記録した視線先が残り続けていたため、
        // 少なくとも本 VM モデル上の視線先記録をクリアするよう修正した。
        // なおディスパッチ順では movement.rs の "stoplook"/"stoplookat" が先に処理する。
        "stoplook" | "stoplookat" => {
            vm.locals.insert(format!("{:08X}.lookat", target.0), 0.0);
            println!("[Script] StopLookAt: {:?}", target);
            Ok(Some(0.0))
        }
        // GetTalkedToPC (idx 50, 実行ハンドラ 0x00524d70 → 本体 FUN_0050fb60):
        // 本体は対象アクターの「PCと会話済み」状態 (Test()) を返す。
        // 未同定・シーム: 現行のデータ源は VM locals の "<id>.talkedtopc" キーで、
        // エンジン側から書く経路が無いため実質常時 0.0 (範囲外・要別レーン)。
        "gettalkedtopc" => {
            let key = format!("{:08X}.talkedtopc", target.0);
            let talked = vm.locals.get(&key).copied().unwrap_or(0.0) != 0.0;
            Ok(Some(if talked { 1.0 } else { 0.0 }))
        }
        // GetTalkedToPCParam (idx 172, 実行ハンドラ 0x00524d90 → 本体 FUN_0050fb60):
        // 引数のアクターについて GetTalkedToPC と同じ本体を評価する。
        // 未同定・シーム: データ源は gettalkedtopc と同じ locals キー (書く経路なし)。
        "gettalkedtopcparam" => {
            if !args.is_empty() {
                let other_actor = get_form_id(&args[0])?;
                let key = format!("{:08X}.talkedtopc", other_actor.0);
                let talked = vm.locals.get(&key).copied().unwrap_or(0.0) != 0.0;
                return Ok(Some(if talked { 1.0 } else { 0.0 }));
            }
            Ok(Some(0.0))
        }
        // IsGreetingPlayer (idx 123, 実行ハンドラ 0x0052fa40 → 本体 FUN_00513df0):
        // 本体は対象の挨拶相手 (owner) がプレイヤーなら 1.0 を返す。
        // 未同定・シーム: 現行は常時 0.0 のプレースホルダ (挨拶状態は VM に無い)。
        "isgreetingplayer" => Ok(Some(0.0)),
        // IsTalking (idx 141, 実行ハンドラ 0x005281e0 → 本体 FUN_00511490):
        // 本体は subject アクター自身の発話状態を返す。
        // 未同定・シーム: 現行は subject を見ず、全体の say_queue が空かどうかで
        // 代用しているため、他者の発話でも subject が「話している」ことになる。
        "istalking" => {
            let talking = !vm.say_queue.is_empty();
            Ok(Some(if talking { 1.0 } else { 0.0 }))
        }
        // GetDialogueEmotion (idx 435, 実行ハンドラ 0x0052e420 → 本体 FUN_00513310):
        // 本体は対象が MobileObject なら GetEmotion() を返し、感情を使用しない
        // (useEmotion が偽) 場合は -1.0 を返す。それ以外は 0.0。
        // 未同定・シーム: 現行は常時 0.0 で、正典の -1.0 の場合分けが無い
        // (VM に対象の感情状態が無いため、範囲外・要別レーン)。
        "getdialogueemotion" => {
            Ok(Some(0.0)) // Neutral
        }
        // GetDialogueEmotionValue (idx 436, 実行ハンドラ 0x0052e440 → 本体 FUN_00513390):
        // 正典本体は out を 0.0 に初期化し、対象参照への照会 (v182) の結果を
        // out へ代入しない (本体に他の代入が無い)。旧実装の常時 50.0 は
        // 根拠のない発明値のため、正典どおり 0.0 へ修正した。
        "getdialogueemotionvalue" => Ok(Some(0.0)),
        // SayTo (idx 52, 実行ハンドラ FUN_00534660): 引数 = (Actor, Topic,
        // Integer 任意, Integer 任意)。引数順 (相手→トピック) は正典と一致。
        // 未同定・シーム: 現行は say_queue へ積むのみで、第3・第4引数のフラグと
        // 発話プロセス (範囲外の会話エンジン) を扱わない。
        "sayto" => {
            if args.len() >= 2 {
                let listener = get_form_id(&args[0])?;
                let topic_str = match &args[1] {
                    Expr::Variable(v) => v.clone(),
                    Expr::Number(n) => format!("{:08X}", *n as u32),
                    _ => "GenericTopic".to_string(),
                };
                vm.push_say(Some(target), topic_str.clone(), Some(listener));
                println!(
                    "[Script] SayTo: Speaker {:?}, Listener {:?}, Topic {}",
                    target, listener, topic_str
                );
            }
            Ok(Some(0.0))
        }
        // SayDone / GetSayDone
        // 非正典・シーム: ScriptFunction テーブル (exe 0xF54B78, 568 件) に
        // SayDone / GetSayDone は存在しない (未同定シーム、移植側追加)。
        "saydone" | "getsaydone" => {
            let done = vm.say_queue.is_empty();
            Ok(Some(if done { 1.0 } else { 0.0 }))
        }
        // GetIsVoiceType (idx 427, 実行ハンドラ FUN_00524040 → 本体 FUN_005103f0):
        // 本体は subject のベースフォームからボイスタイプ ID を取得する
        // (フォーム種別 0x16 ならその値、0x2a/0x2b なら query 経由) して引数と比較する。
        // 未同定・シーム: 現行のデータ源は VM locals の "<id>.voicetype" キーで、
        // ベースフォームから書く経路が無いため実質常時不一致 (範囲外・要別レーン)。
        "getisvoicetype" => {
            if !args.is_empty() {
                let vt_id = get_form_id(&args[0])?;
                let key = format!("{:08X}.voicetype", target.0);
                let current_vt = vm.locals.get(&key).copied().unwrap_or(0.0) as u32;
                return Ok(Some(if current_vt == vt_id.0 { 1.0 } else { 0.0 }));
            }
            Ok(Some(0.0))
        }
        // AddTopic (idx 88, 実行ハンドラ FUN_00526640):
        // 正典はプレイヤーのトピック管理 (FUN_00775c00(topic, 1, 0)) へ追加する。
        // 現行の quest_manager.add_topic がそのモデル対応物。
        "addtopic" => {
            if !args.is_empty() {
                let topic_str = match &args[0] {
                    Expr::Variable(v) => v.clone(),
                    Expr::Number(n) => format!("{:08X}", *n as u32),
                    _ => "GenericTopic".to_string(),
                };
                vm.quest_manager.add_topic(&topic_str);
                println!("[Script] AddTopic: {}", topic_str);
            }
            Ok(Some(0.0))
        }
        // RemoveTopic
        // 非正典・シーム: ScriptFunction テーブルに RemoveTopic は存在しない
        // (未同定シーム、移植側追加。正典ではトピックの除去手段は提供されていない)。
        "removetopic" => {
            if !args.is_empty() {
                let topic_str = match &args[0] {
                    Expr::Variable(v) => v.clone(),
                    Expr::Number(n) => format!("{:08X}", *n as u32),
                    _ => "GenericTopic".to_string(),
                };
                vm.quest_manager.remove_topic(&topic_str);
                println!("[Script] RemoveTopic: {}", topic_str);
            }
            Ok(Some(0.0))
        }
        // GetInVoiceList
        // 非正典・シーム: ScriptFunction テーブルに GetInVoiceList は存在しない
        // (未同定シーム、移植側追加)。
        "getinvoicelist" => {
            if !args.is_empty() {
                let list_id = get_form_id(&args[0])?;
                let key = format!("{:08X}.invoicelist.{:08X}", target.0, list_id.0);
                let in_list = vm.locals.get(&key).copied().unwrap_or(0.0) != 0.0;
                return Ok(Some(if in_list { 1.0 } else { 0.0 }));
            }
            Ok(Some(0.0))
        }
        // StartConversation (idx 86, 実行ハンドラ FUN_00526360):
        // 引数 = (相手参照, Topic 任意, 参照 任意 x2, Integer 任意 x2) の 6 個。
        // 正典は両者が有効なアクターで生存状態等の条件を満たす場合に会話パッケージを
        // 開始し、プレイヤーが subject の場合は相手側へ開始要求 (FUN_004ee000) する。
        // 未同定・シーム: 現行は第1引数だけを見て locals に印を付けるのみで、
        // 条件判定も会話開始自体も無い (範囲外の AI/会話エンジン)。
        "startconversation" => {
            if !args.is_empty() {
                let other_actor = get_form_id(&args[0])?;
                let key = format!("{:08X}.in_conversation", target.0);
                vm.locals.insert(key, 1.0);
                println!(
                    "[Script] StartConversation: Speaker {:?}, Target {:?}",
                    target, other_actor
                );
            }
            Ok(Some(0.0))
        }
        // ForceGreeting
        // 非正典・シーム: ScriptFunction テーブルに ForceGreeting は存在しない
        // (未同定シーム、移植側追加)。
        "forcegreeting" => {
            let key = format!("{:08X}.forcegreeting", target.0);
            vm.locals.insert(key, 1.0);
            println!("[Script] ForceGreeting: Actor {:?}", target);
            Ok(Some(0.0))
        }
        // Goodbye
        // 非正典・シーム: ScriptFunction テーブルに Goodbye は存在しない
        // (未同定シーム、移植側追加)。
        "goodbye" => {
            vm.locals.insert("dialogue.goodbye".to_string(), 1.0);
            println!("[Script] Goodbye executed");
            Ok(Some(0.0))
        }
        // IsFacingUp (idx 106, 実行ハンドラ 0x00527d20 → 本体 FUN_00514dd0):
        // 本体は対象の物理/ラグドール状態から上向きかを判定する。
        // 未同定・シーム: 現行のデータ源は VM locals の "<id>.isfacingup" キーで
        // 書く経路が無いため実質常時 0.0。なおディスパッチ順では movement.rs の
        // 同名分岐が先に処理する (本分岐は直接呼出時のみ到達)。
        "isfacingup" => {
            let key = format!("{:08X}.isfacingup", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // IsTalkingActivatorActor (idx 370, 実行ハンドラ 0x0052c710 → 本体 FUN_00512da0):
        // 引数 (参照) が必須で、本体は subject のベースフォームが Talking Activator
        // (種別 0x16) で、その話者 (FUN_004a7c60) が引数と一致すれば 1.0 を返す。
        // 未同定・シーム: 現行は引数を無視し locals の印を読むだけであり、
        // 引数なしでも値を返してしまう点で正典と相違 (範囲外・要別レーン)。
        "istalkingactivatoractor" => {
            let key = format!("{:08X}.istalkingactivator", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // IsActorTalkingThroughActivator (idx 430, 実行ハンドラ 0x0052e150 →
        // 本体 FUN_00513280): 本体は対象が Talking Activator 経由で発話中かを返す。
        // 未同定・シーム: 現行のデータ源は VM locals の印で書く経路が無く実質常時 0.0。
        "isactortalkingthroughactivator" => {
            let key = format!("{:08X}.talkingthroughactivator", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // ShowDialogSubtitles (idx 356, 実行ハンドラ FUN_0051e9d0):
        // 正典名は ShowDialogSubtitles で、任意の Integer 引数の真偽を
        // 字幕表示フラグ DAT_0108c3f1 へそのまま設定する。
        // 旧実装は非正典名 "showsubtitle"/"showsubtitles" しか無く、実スクリプトの
        // ShowDialogSubtitles が未処理になっていたため正典名を追加した
        // (旧名称は移植側エイリアスとして残すシーム)。
        "showdialogsubtitles" | "showsubtitle" | "showsubtitles" => {
            let enable = if !args.is_empty() {
                vm.eval_ast_expr(&args[0], subject)? != 0.0
            } else {
                true
            };
            vm.locals
                .insert("showsubtitles".to_string(), if enable { 1.0 } else { 0.0 });
            println!("[Script] ShowSubtitles: {}", enable);
            Ok(Some(0.0))
        }
        // HasBeenEaten (idx 127, 実行ハンドラ 0x0052a490 → 本体 FUN_005124a0):
        // 本体は対象の状態チェック (Check() かつ FUN_006f75e0()) で 1.0 を返す。
        // 未同定・シーム: 現行のデータ源は VM locals の "<id>.hasbeeneaten" キーで
        // 書く経路が無いため実質常時 0.0 (範囲外・要別レーン)。
        "hasbeeneaten" => {
            let key = format!("{:08X}.hasbeeneaten", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // Look (idx 92, 実行ハンドラ FUN_005267b0): 引数 = (参照, フラグ)。
        // 正典名は Look で、対象参照へ視線を向ける (フラグ 0 の場合は視線対象の
        // 除去側処理)。旧実装の "lookat" は正典名ではなく、実スクリプトの
        // `Look` が本モジュールでは未処理になっていたため正典名を追加した
        // (ディスパッチ順では movement.rs の "look" が先に処理する)。
        // 未同定・シーム: 第2引数 (フラグ) の除去側処理は本モデルでは未実装。
        "look" | "lookat" => {
            if !args.is_empty() {
                let other_ref = get_form_id(&args[0])?;
                vm.locals
                    .insert(format!("{:08X}.lookat", target.0), other_ref.0 as f32);
                println!(
                    "[Script] LookAt: Target {:?} -> Other {:?}",
                    target, other_ref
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
    fn test_dialogue_opcodes_extended() {
        let mut vm = ScriptVm::new();
        let actor = FormId(0x00020001);
        let player = FormId(0x00000014);

        // saydone (キューが空なら 1.0)
        assert_eq!(
            execute("saydone", &[], Some(actor), &mut vm).unwrap(),
            Some(1.0)
        );

        // sayto
        execute(
            "sayto",
            &[
                Expr::Number(player.0 as f32),
                Expr::Variable("TopicGreeting".into()),
            ],
            Some(actor),
            &mut vm,
        )
        .unwrap();
        assert_eq!(vm.say_queue.len(), 1);
        assert_eq!(
            execute("saydone", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );
        assert_eq!(
            execute("istalking", &[], Some(actor), &mut vm).unwrap(),
            Some(1.0)
        );

        // addtopic / removetopic
        execute(
            "addtopic",
            &[Expr::Variable("TopicRumors".into())],
            None,
            &mut vm,
        )
        .unwrap();
        assert!(vm.quest_manager.has_topic("TopicRumors"));
        execute(
            "removetopic",
            &[Expr::Variable("TopicRumors".into())],
            None,
            &mut vm,
        )
        .unwrap();
        assert!(!vm.quest_manager.has_topic("TopicRumors"));

        // getisvoicetype
        let vt = FormId(0x00030001);
        assert_eq!(
            execute(
                "getisvoicetype",
                &[Expr::Number(vt.0 as f32)],
                Some(actor),
                &mut vm
            )
            .unwrap(),
            Some(0.0)
        );
        vm.locals
            .insert(format!("{:08X}.voicetype", actor.0), vt.0 as f32);
        assert_eq!(
            execute(
                "getisvoicetype",
                &[Expr::Number(vt.0 as f32)],
                Some(actor),
                &mut vm
            )
            .unwrap(),
            Some(1.0)
        );

        // startconversation
        execute(
            "startconversation",
            &[Expr::Number(player.0 as f32)],
            Some(actor),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            vm.locals.get(&format!("{:08X}.in_conversation", actor.0)),
            Some(&1.0)
        );

        // forcegreeting
        execute("forcegreeting", &[], Some(actor), &mut vm).unwrap();
        assert_eq!(
            vm.locals.get(&format!("{:08X}.forcegreeting", actor.0)),
            Some(&1.0)
        );

        // goodbye
        execute("goodbye", &[], None, &mut vm).unwrap();
        assert_eq!(vm.locals.get("dialogue.goodbye"), Some(&1.0));

        // showsubtitles
        execute("showsubtitles", &[Expr::Number(1.0)], None, &mut vm).unwrap();
        assert_eq!(vm.locals.get("showsubtitles"), Some(&1.0));

        // 正典照合の回帰 (2026-12-14 再調査)
        // GetDialogueEmotionValue は 0.0 (本体 FUN_00513390、発明値 50 ではない)
        assert_eq!(
            execute("getdialogueemotionvalue", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );
        // 正典名 ShowDialogSubtitles (idx 356, FUN_0051e9d0) が処理される
        execute(
            "showdialogsubtitles",
            &[Expr::Number(0.0)],
            None,
            &mut vm,
        )
        .unwrap();
        assert_eq!(vm.locals.get("showsubtitles"), Some(&0.0));
        // 正典名 Look / StopLook (idx 92 / 93) が処理され、StopLook で視線先が消える
        execute(
            "look",
            &[Expr::Number(0x00040001 as f32)],
            Some(actor),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            vm.locals.get(&format!("{:08X}.lookat", actor.0)),
            Some(&(0x00040001_u32 as f32))
        );
        execute("stoplook", &[], Some(actor), &mut vm).unwrap();
        assert_eq!(
            vm.locals.get(&format!("{:08X}.lookat", actor.0)),
            Some(&0.0)
        );

        // lookat / stoplookat
        let other = FormId(0x00040001);
        execute(
            "lookat",
            &[Expr::Number(other.0 as f32)],
            Some(actor),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            vm.locals.get(&format!("{:08X}.lookat", actor.0)),
            Some(&(other.0 as f32))
        );
        execute("stoplookat", &[], Some(actor), &mut vm).unwrap();
    }
}
