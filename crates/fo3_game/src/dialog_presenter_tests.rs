//! DialogMenu タイル提示の実データ検証。
//!
//! 出荷 BSA (Misc / Textures) から dialog_menu.xml を読み、本番の
//! 提示器 (`DialogPresenter::render`) へ実データの会話を流す:
//! - CG01 の父 (CG01Dad) との実会話: 挨拶セリフ表示フェーズで
//!   背景・話者名 (font 7、右寄せ)・セリフ本文 (font 6) の配置が
//!   XML の式どおりになること、トピックフェーズでリスト・
//!   ブラケット・各行の配置と選択行の `_line_alpha` が
//!   XML / 供給規則どおりになること
//! - CG03 の GOAT 質問: 質問 INFO の TCLT リンクから実データの
//!   回答トピックがそのまま行になること
//! - スピーチチャレンジ: DNAM を持つ実 INFO の選択肢に
//!   "[Speech, NN%]" が合成され、実描画されること
//!
//! 期待値は XML の定数と独立 .fnt リーダの実測から算出する
//! (提示器の内部値を期待値に使わない)。実データが無い環境では
//! graceful skip する。

use fo3_engine::ui::dialog::{DialogChoice, DialogPhase, DialogState};
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_render::menu_tile::{DrawItem, TileFont};
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::dialog_presenter::{display_prompt, DialogPresenter};

const W: f32 = 1280.0;
const H: f32 = 720.0;

fn load_vfs() -> Option<VfsManager> {
    let data_dir = crate::test_data_paths::data_dir();
    let misc = format!("{data_dir}/Fallout - Misc.bsa");
    let textures = format!("{data_dir}/Fallout - Textures.bsa");
    if !std::path::Path::new(&misc).exists() || !std::path::Path::new(&textures).exists() {
        eprintln!("skip: game-data BSA not present");
        return None;
    }
    let mut vfs = VfsManager::new();
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&misc).expect("misc bsa"));
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&textures).expect("textures bsa"));
    Some(vfs)
}

fn load_ctx() -> Option<EsmMasterContext> {
    let esm_path = crate::test_data_paths::esm_path();
    if !std::path::Path::new(&esm_path).exists() {
        eprintln!("skip: Fallout3.esm not present");
        return None;
    }
    let mut reader = EsmReader::open(&esm_path).expect("open esm");
    Some(EsmMasterContext::load_from_reader(&mut reader).expect("load master"))
}

/// フォント 6 (正規対応表の glow_monofonto_vl_dialogs) を独立に読む。
fn font6(vfs: &mut VfsManager) -> TileFont {
    let bytes = vfs
        .read("textures/fonts/glow_monofonto_vl_dialogs.fnt")
        .expect("font6 bytes");
    fo3_render::menu_tile::fontset::parse_fnt(&bytes).expect("parse font6")
}

/// フォント 7 (正規対応表の baked-in_monofonto_large) を独立に読む。
fn font7(vfs: &mut VfsManager) -> TileFont {
    let bytes = vfs
        .read("textures/fonts/baked-in_monofonto_large.fnt")
        .expect("font7 bytes");
    fo3_render::menu_tile::fontset::parse_fnt(&bytes).expect("parse font7")
}

/// 指定タイルのテキスト描画項目を出現順に集める。
fn text_items<'a>(items: &'a [DrawItem], tile: &str) -> Vec<&'a DrawItem> {
    items
        .iter()
        .filter(|it| matches!(it, DrawItem::Text { tile: t, .. } if t == tile))
        .collect()
}

/// テキスト項目のグリフ総数。
fn glyph_count(item: &DrawItem) -> usize {
    let DrawItem::Text { glyphs, .. } = item else {
        panic!("text item expected");
    };
    glyphs.len()
}

/// テキスト項目のグリフ列の (左端, 右端, 先頭 y)。
fn glyph_extent(item: &DrawItem) -> (f32, f32, f32) {
    let DrawItem::Text { glyphs, .. } = item else {
        panic!("text item expected");
    };
    let first = glyphs.first().expect("glyphs").rect;
    let right = glyphs
        .iter()
        .map(|g| g.rect[0] + g.rect[2])
        .fold(f32::MIN, f32::max);
    (first[0], right, first[1])
}

fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1.0
}

/// CG01 の父との実会話を構築する (挨拶 + トピック群)。
///
/// 実データの構造 (実測): CG01 の父のセリフは Conversation 型
/// DIAL `CG01DadSpeech` の INFO 20 件が担い、全 INFO が
/// QSTI = CG01 を持つ。topic_map 中で CG01 クエスト所属の
/// DIAL はこの 1 件のみ。`find_npc_dialogue` は is_topic()
/// の DIAL だけを返すためこの会話を含まず、話者フィルタも
/// 廃止済み (Phase 11a、汎用トピック全件を返す) なので、
/// 会話の構築には使えない。
fn dad_conversation(ctx: &EsmMasterContext) -> Option<(String, DialogState)> {
    let dad = ctx.npc_map.values().find(|n| n.edid == "CG01Dad")?;
    let name = dad.full_name.clone().unwrap_or_else(|| dad.edid.clone());
    let cg01 = ctx.quest_edid_map.get("CG01").copied()?;
    let (_dial, infos) = ctx
        .topic_map
        .values()
        .find(|(d, _)| d.quests.contains(&cg01))?;
    let lines: Vec<&fo3_esm::records::InfoRecord> = infos
        .iter()
        .filter(|i| i.quest_id == Some(cg01) && !i.response_text.is_empty())
        .collect();
    let greeting = lines.first()?.response_text.clone();
    // トピック行は同会話の後続の実セリフを標本にする (提示器の
    // 行高・累積配置を実データの文字列で測るため)。
    let choices: Vec<DialogChoice> = lines
        .iter()
        .skip(1)
        .take(5)
        .map(|info| {
            DialogChoice::simple(
                info.response_text.clone(),
                info.response_text.clone(),
                info.flags & 0x01 != 0,
                None,
                None,
                Some(info.form_id),
            )
        })
        .collect();
    if choices.is_empty() {
        return None;
    }
    Some((name.clone(), DialogState::new(&name, &greeting, choices)))
}

#[test]
fn cg01_dad_conversation_tiles() {
    let (Some(mut vfs), Some(ctx)) = (load_vfs(), load_ctx()) else {
        return;
    };
    let Some((name, mut state)) = dad_conversation(&ctx) else {
        eprintln!("skip: CG01Dad dialogue not found");
        return;
    };
    let f6 = font6(&mut vfs);
    let f7 = font7(&mut vfs);
    let greeting = state.current_speech.clone();
    let mut presenter = DialogPresenter::new();
    let mut batch = TextBatch::default();
    assert!(
        presenter.render(&state, &mut batch, &mut vfs, W, H),
        "タイル提示が成功すること"
    );

    // --- セリフ表示フェーズ ---
    // DM_CenterHeight.y = 画面高 × 0.8 = 576。
    let center = presenter.tile_box("DM_CenterHeight", W, H).expect("center").rect;
    assert!(approx(center[1], 576.0), "center y: {center:?}");
    // 背景: x = (1280 − 1080) / 2 = 100、幅 1080 (XML の式)。
    let bg = presenter.tile_box("DM_TextBackground", W, H).expect("bg").rect;
    assert!(approx(bg[0], 100.0) && approx(bg[2], 1080.0), "bg: {bg:?}");
    // 話者名: font 7、右寄せ。右寄せは送り幅 (advance)
    // の右端をタイル右端 = 1280 − 50 = 1230 に揃える。末尾
    // グリフのインク右端は、そのグリフの右カーニング
    // (advance − width) の分だけ内側になるため、期待値は
    // 独立 .fnt 実測の末尾カーニングを差し引いて算出する。
    // 同様に先頭グリフのインク上端は、タイル y = 170 に
    // (基準アセント − 当該字のアセント) を加えた位置になる。
    let lay7 = f7.layout(&name, 0.0);
    let last7 = lay7.lines[0].last().expect("name glyphs");
    let first7 = lay7.lines[0].first().expect("name glyphs");
    let trailing = lay7.width - (last7.x + last7.w);
    let items = presenter.draw_items().to_vec();
    let name_items = text_items(&items, "DM_SpeakerNameLabel");
    assert_eq!(name_items.len(), 1, "話者名テキストは 1 件");
    let (nx, nright, ny) = glyph_extent(name_items[0]);
    assert!(
        approx(nright, 1230.0 - trailing),
        "name right edge: {nright} (trailing kern {trailing})"
    );
    assert!(approx(ny, 170.0 + first7.y), "name y: {ny}");
    assert!(nx < nright, "name glyphs exist");
    let _ = name;
    // セリフ本文: font 6、左端 = 背景 x + 60 = 160、幅 ≤ 960、
    // グリフ数は独立実測 (wrap 960) と一致する。
    let speech_items = text_items(&items, "DM_SpeakerText");
    assert_eq!(speech_items.len(), 1, "セリフテキストは 1 件");
    let (sx, sright, _) = glyph_extent(speech_items[0]);
    assert!(approx(sx, 160.0), "speech x: {sx}");
    assert!(sright - sx <= 960.0 + 1.0, "speech width: {}", sright - sx);
    let expect_glyphs: usize = f6
        .layout(&greeting, 960.0)
        .lines
        .iter()
        .map(|l| l.len())
        .sum();
    assert_eq!(glyph_count(speech_items[0]), expect_glyphs, "speech glyphs");

    // --- トピックフェーズ ---
    // advance() の戻り値は「会話が完全に終了したか」であって
    // フェーズ遷移の成否ではない (fo3_engine::ui::dialog の
    // advance_with_vm の doc が正本)。遷移は phase で検証する。
    let mut vm = fo3_script::ScriptVm::new();
    state.advance_with_vm(&mut vm);
    assert_eq!(state.phase, DialogPhase::ShowingTopics);
    let mut batch = TextBatch::default();
    assert!(presenter.render(&state, &mut batch, &mut vfs, W, H));

    // 行高の独立実測: font 6 実測高 (wrap = リスト幅 1010 − 40)
    // + _VerticalSpacing 20。リスト高 = 合計 (110 で下限)。
    let heights: Vec<f32> = state
        .choices
        .iter()
        .map(|c| f6.layout(&display_prompt(c), 970.0).height + 20.0)
        .collect();
    let content_h: f32 = heights.iter().sum();
    let list_h = content_h.max(110.0);
    let list = presenter.tile_box("DM_TopicList", W, H).expect("list").rect;
    assert!(approx(list[0], 120.0), "list x: {list:?}");
    assert!(approx(list[2], 1010.0), "list w: {list:?}");
    assert!(approx(list[3], list_h), "list h: {list:?} vs {list_h}");
    // リスト y: 中央 576 を軸に、画面下端 − 40 でクランプ。
    let expect_y = (576.0 - list[3] / 2.0).min(H - list[3] - 40.0);
    assert!(approx(list[1], expect_y), "list y: {} vs {expect_y}", list[1]);
    // 背景 (トピック時): y = リスト y − 50、高さ = リスト高 + 90。
    let bg2 = presenter.tile_box("DM_TextBackground", W, H).expect("bg2").rect;
    assert!(approx(bg2[1], list[1] - 50.0), "bg2 y: {bg2:?}");
    assert!(approx(bg2[3], list[3] + 90.0), "bg2 h: {bg2:?}");
    // ブラケット: 上 = リスト y − 20 / 高さ 40、下 = リスト底 + 10。
    let top = presenter.tile_box("DM_TopBracket", W, H).expect("top bracket").rect;
    assert!(approx(top[1], list[1] - 20.0) && approx(top[3], 40.0), "top: {top:?}");
    let bottom = presenter
        .tile_box("DM_BottomBracket", W, H)
        .expect("bottom bracket")
        .rect;
    assert!(
        approx(bottom[1], list[1] + list[3] + 10.0) && approx(bottom[3], 40.0),
        "bottom: {bottom:?}"
    );
    // 各行: 位置は累積どおり、string は表示文字列そのもの。
    let mut prefix = 0.0f32;
    for (i, choice) in state.choices.iter().enumerate() {
        let root = presenter.topic_root(i).expect("topic root");
        let fed = presenter
            .tile_trait_string_at(root, "string", W, H)
            .expect("fed string");
        assert_eq!(fed, display_prompt(choice), "row {i} string");
        let b = presenter.tile_box_at(root, W, H).expect("row box").rect;
        assert!(approx(b[1], list[1] + prefix), "row {i} y: {b:?}");
        assert!(approx(b[3], heights[i]), "row {i} h: {b:?}");
        prefix += heights[i];
    }
    // _line_alpha: 選択行のテキスト alpha = 1.0、他行 = 128/255。
    let items = presenter.draw_items().to_vec();
    let rows = text_items(&items, "ListItemText");
    assert_eq!(rows.len(), state.choices.len(), "行テキスト数");
    for (i, item) in rows.iter().enumerate() {
        let DrawItem::Text { color, .. } = item else {
            unreachable!()
        };
        let expect = if i == state.selected_index {
            1.0
        } else {
            128.0 / 255.0
        };
        assert!(
            (color[3] - expect).abs() <= 0.01,
            "row {i} alpha: {} vs {expect}",
            color[3]
        );
    }
}

#[test]
fn goat_question_topics() {
    let (Some(mut vfs), Some(ctx)) = (load_vfs(), load_ctx()) else {
        return;
    };
    let Some(&cg03) = ctx.quest_edid_map.get("CG03") else {
        eprintln!("skip: CG03 quest not found");
        return;
    };
    // GOAT 質問 DIAL (CG03 所属) から TCLT を持つ INFO を
    // 1 件選び、回答トピックを実データで引く。実測: EDID に
    // "GOAT" を含む DIAL は出荷データに存在しないため、その
    // 条件では永遠に見つからない。試験官 Brotch の開始 DIAL
    // (CG03BrotchStart*) を優先し、EDID 順で決定的に選ぶ。
    let by_id: std::collections::HashMap<FormId, &fo3_esm::records::DialRecord> = ctx
        .topic_map
        .values()
        .map(|(d, _)| (d.form_id, d))
        .collect();
    let mut dials: Vec<&(fo3_esm::records::DialRecord, Vec<fo3_esm::records::InfoRecord>)> = ctx
        .topic_map
        .values()
        .filter(|(d, _)| d.quests.contains(&cg03))
        .collect();
    dials.sort_by(|a, b| a.0.edid.cmp(&b.0.edid));
    dials.sort_by_key(|(d, _)| !d.edid.contains("BrotchStart"));
    let mut built: Option<(String, Vec<String>)> = None;
    for (dial, infos) in dials {
        for info in infos {
            if info.choices.is_empty() || info.response_text.is_empty() {
                continue;
            }
            let answers: Vec<String> = info
                .choices
                .iter()
                .filter_map(|id| by_id.get(id))
                .map(|d| {
                    d.prompt
                        .clone()
                        .unwrap_or_else(|| d.edid.clone())
                })
                .collect();
            if answers.len() >= 2 {
                built = Some((info.response_text.clone(), answers));
                break;
            }
        }
        if built.is_some() {
            break;
        }
    }
    let Some((question, answers)) = built else {
        eprintln!("skip: GOAT question with TCLT answers not found");
        return;
    };
    // 話者は実データの Brotch (見つからなければ試験を skip)。
    let Some(teacher) = ctx
        .npc_map
        .values()
        .find(|n| n.edid.to_lowercase().contains("brotch"))
    else {
        eprintln!("skip: Brotch NPC not found");
        return;
    };
    let tname = teacher
        .full_name
        .clone()
        .unwrap_or_else(|| teacher.edid.clone());
    let choices: Vec<DialogChoice> = answers
        .iter()
        .map(|a| DialogChoice::simple(a.clone(), String::new(), false, None, None, None))
        .collect();
    let mut state = DialogState::new(&tname, &question, choices);
    // advance() の戻り値の意味は cg01 のテストの注記どおり
    // (終了したか否か)。遷移は phase で検証する。
    let mut vm = fo3_script::ScriptVm::new();
    state.advance_with_vm(&mut vm);
    assert_eq!(state.phase, DialogPhase::ShowingTopics);
    let mut presenter = DialogPresenter::new();
    let mut batch = TextBatch::default();
    assert!(presenter.render(&state, &mut batch, &mut vfs, W, H));
    // 回答行が実データのプロンプトそのまま並ぶこと
    // (原典 DialogState::new はモックの Goodbye を自動付加しない)。
    assert_eq!(state.choices.len(), answers.len());
    for (i, answer) in answers.iter().enumerate() {
        let root = presenter.topic_root(i).expect("topic root");
        let fed = presenter
            .tile_trait_string_at(root, "string", W, H)
            .expect("fed string");
        assert_eq!(&fed, answer, "GOAT answer row {i}");
    }
    let list = presenter.tile_box("DM_TopicList", W, H).expect("list").rect;
    assert!(approx(list[2], 1010.0), "GOAT list w: {list:?}");
    // 質問文 (セリフ) はトピックフェーズでは描かれない
    // (DM_SpeakerText は _ShowingText の間だけ可視)。
    let items = presenter.draw_items().to_vec();
    assert!(
        text_items(&items, "DM_SpeakerText").is_empty(),
        "トピックフェーズでセリフ本文は出ない"
    );
}

#[test]
fn speech_challenge_suffix_rendered() {
    let (Some(mut vfs), Some(ctx)) = (load_vfs(), load_ctx()) else {
        return;
    };
    // DNAM (スピーチチャレンジ) を持つ実 INFO を 1 件探す。
    let mut found: Option<(String, String, FormId)> = None;
    for (dial, infos) in ctx.topic_map.values() {
        for info in infos {
            if info.speech_challenge.is_none() {
                continue;
            }
            let prompt = info
                .prompt_override
                .clone()
                .or_else(|| dial.prompt.clone())
                .unwrap_or_else(|| dial.edid.clone());
            if !prompt.is_empty() {
                found = Some((prompt, info.response_text.clone(), info.form_id));
                break;
            }
        }
        if found.is_some() {
            break;
        }
    }
    let Some((prompt, response, info_id)) = found else {
        eprintln!("skip: speech challenge INFO not found");
        return;
    };
    let f6 = font6(&mut vfs);
    let mut choice = DialogChoice::simple(prompt.clone(), response, false, None, None, Some(info_id));
    choice.challenge_chance = Some(74.0);
    let mut state = DialogState::new("NPC", "greeting", vec![choice]);
    // advance() の戻り値の意味は cg01 のテストの注記どおり
    // (終了したか否か)。遷移は phase で検証する。
    let mut vm = fo3_script::ScriptVm::new();
    state.advance_with_vm(&mut vm);
    assert_eq!(state.phase, DialogPhase::ShowingTopics);
    let mut presenter = DialogPresenter::new();
    let mut batch = TextBatch::default();
    assert!(presenter.render(&state, &mut batch, &mut vfs, W, H));
    let root = presenter.topic_root(0).expect("topic root");
    let fed = presenter
        .tile_trait_string_at(root, "string", W, H)
        .expect("fed string");
    assert_eq!(fed, format!("{prompt} [Speech, 74%]"), "challenge display");
    // サフィックス込みで実際にグリフが増えていること。
    // 行数は choices と同数 (DialogState::new が末尾へ自動付加
    // する Goodbye 選択肢の行を含む)。先頭行がチャレンジ行。
    let items = presenter.draw_items().to_vec();
    let rows = text_items(&items, "ListItemText");
    assert_eq!(rows.len(), state.choices.len());
    let plain: usize = f6.layout(&prompt, 970.0).lines.iter().map(|l| l.len()).sum();
    assert!(
        glyph_count(rows[0]) > plain,
        "suffix glyphs drawn: {} vs plain {plain}",
        glyph_count(rows[0])
    );
}
