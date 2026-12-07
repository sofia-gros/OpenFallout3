//! VV-103 下書き: 大型の FaceGen 組み立て群。
//!
//! 根拠: 正典 staging ファイル `src/f3staging/f3blk_00580000_o2.cpp` の
//! 各関数本体トレース。読み込み・型確認・文字列整形は名前つきシーム
//! として分離し、本体のループ範囲・分岐・呼出順序をイベント列で再現する。

/// 組み立て操作のイベント。
#[derive(Debug, Clone, PartialEq)]
pub enum BuildEvent {
    /// パス文字列の設定 (内容)
    SetPath(String),
    /// ファイルのキュー登録 (パス)
    Queue(String),
    /// モデル要求の処理 (識別子)
    ProcessModel(u32),
    /// メッシュ読み込み (識別子, index)
    LoadMesh(u32, u32),
    /// パスからのタスク読み込み (識別子, index)
    LoadTask(u32, u32),
    /// テクスチャ読み込み (パス, a, b)
    LoadTexture(String, i32, i32),
    /// 形状の名前設定 (名前)
    SetGeometryName(String),
    /// 親への取付 (親の別, 形状)
    Attach(u8, u32),
    /// テクスチャ設定 (対象)
    SetTexture(u32),
    /// フラグ書込み (対象)
    SetFlag(u32),
}

/// 原典 0x0058ff50: フォームのメッシュを 2 バリアント分組み立てる。
/// 回転行列の Y 回転 (-1.5707964f) 設定は構築直後。
/// form が無ければ何もしない。i=0,1 のループで:
/// 名前を "Meshes\\%s" で作り、派生名 (第1シーム i) と追加名
/// (第2シーム i) を作る。ファイルが見つからなければ i==0 のとき
/// だけ派生名・追加名を -1 で作り直し、loader は i==0 のまま
/// 生成してから i=2 にしてループを終わらせる (この回の処理自体は続く)。
/// 読み込めたら形状を取り (シーム)、形状があれば i==1 のとき
/// flags|=1、名前を設定 (0x0058aa70 相当の接尾辞名)、後処理、
/// "Textures\\%s" のテクスチャを読み、あれば型付きプロパティへ
/// 設定する。プロパティ 0 が無ければ生成して付ける。
/// 形状に子要素があれば reset 時は (片付け→移動/回転の設定→
/// 親0 へ取付)、そうでなければ親1 へ取付。子要素が無ければ
/// 回転を設定して親0 へ取付。最後に形状とテクスチャをクリアする。
pub struct MeshVariantInput {
    /// フォームがあるか
    pub has_form: bool,
    /// モデルのパス
    pub model_path: String,
    /// テクスチャのパス
    pub texture_path: String,
    /// バリアントごとのファイル発見有無
    pub file_found: [bool; 2],
    /// バリアントごとの形状 (識別子と子要素有無)
    pub geometry: [Option<(u32, bool)>; 2],
    /// テクスチャが得られたか
    pub has_texture: bool,
    /// 型付きプロパティがあるか
    pub has_typed_property: bool,
    /// プロパティ 0 があるか
    pub has_property0: bool,
}

/// 原典 0x0058ff50 本体 (上記コメント参照)。
/// derive は (名前, i) → 派生名を返すシーム (2系統を index で区別)。
pub fn build_mesh_variants(
    input: &MeshVariantInput,
    reset: bool,
    derive: &mut dyn FnMut(u8, &str, i32) -> String,
    load_geometry: &mut dyn FnMut(u32) -> Option<(u32, bool)>,
    events: &mut Vec<BuildEvent>,
) {
    if !input.has_form {
        return;
    }
    let mut i: i32 = 0;
    while i < 2 {
        let name = format!("Meshes\\{}", input.model_path);
        let mut file = derive(0, &name, i);
        let mut extra_file = derive(1, &name, i);
        let found = if i >= 0 && (i as usize) < 2 { input.file_found[i as usize] } else { false };
        let mut loader_ready = false;
        // 正典: 未発見フォールバックでは loader を i==0 のまま生成して
        // から i=2 にする。読込シームへ渡す index は変更前の i。
        let mut loader_index = i;
        if !found {
            if i == 0 {
                file = derive(0, &name, -1);
                extra_file = derive(1, &name, -1);
                loader_ready = true;
                loader_index = i;
                i = 2;
            }
        } else {
            loader_ready = true;
        }
        let _ = (file, extra_file);
        let geometry = if loader_ready {
            load_geometry(loader_index as u32)
        } else {
            None
        };
        if let Some((geometry_id, has_child)) = geometry {
            if i == 1 {
                events.push(BuildEvent::SetFlag(geometry_id));
            }
            events.push(BuildEvent::SetGeometryName(format!("variant:{i}")));
            events.push(BuildEvent::ProcessModel(geometry_id));
            let texture_name = format!("Textures\\{}", input.texture_path);
            events.push(BuildEvent::LoadTexture(texture_name, 0, 0));
            if input.has_texture && input.has_typed_property {
                events.push(BuildEvent::SetTexture(geometry_id));
            }
            if !input.has_property0 {
                events.push(BuildEvent::ProcessModel(geometry_id));
            }
            if has_child {
                if reset {
                    events.push(BuildEvent::Attach(0, geometry_id));
                } else {
                    events.push(BuildEvent::Attach(1, geometry_id));
                }
            } else {
                events.push(BuildEvent::Attach(0, geometry_id));
            }
        }
        i += 1;
    }
}

/// 原典 0x00591e20 の入力: 外観データ。
pub struct AppearanceInput {
    /// 年齢属性 (丸め後の char 化は本体で行う)
    pub age_value: f32,
    /// 目のテクスチャ名 (あれば)
    pub eyes_texture: Option<String>,
    /// 髪のモデル識別子 (あれば)
    pub hair_model: Option<u32>,
    /// 髪のテクスチャ名
    pub hair_texture: String,
    /// 頭部テクスチャが得られたか (取得関数の戻り)
    pub head_texture: Option<String>,
    /// 8 パーツの (モデル, テクスチャ名)
    pub parts: [Option<(u32, String)>; 8],
    /// テクスチャリング有効か
    pub texturing_enabled: bool,
    /// 性別 (詳細パス構築の引数)
    pub sex: i32,
    /// 頭部パーツ列 (モデル識別子)
    pub head_parts: Vec<Option<u32>>,
}

/// 原典 0x00591e20: 外観アセットのキュー登録。
/// 構築 (シーム) の後、外観データを作る (シーム)。
/// 年齢 = (char)丸め(属性(0,0))。目があれば接頭辞+テクスチャ名、
/// 無ければ既定パス (シーム文字列) をキューする。
/// 髪があればモデル処理 → 接頭辞+テクスチャ名をキュー → 読み込み(9)。
/// 頭部テクスチャが得られればキューする。
/// パーツ走査 (0..8、6/7 は skip、モデル/テクスチャが無いものは skip):
/// shader index は 0/1 で 14、他は 1。接頭辞+テクスチャ名をキューし、
/// パーツ 0 かつ年齢>=0 かつ詳細パスが作れればそれもキューし、
/// 法線名 (シーム) をキューし、テクスチャリング有効かつ index 14
/// なら変換パス (シーム) をキューする。
/// 第2走査 (0..8): モデルがあり長さがあれば 処理→読み込み→タスク。
/// 頭部パーツ列: モデルがあり長さがあれば 処理→読み込み→タスク
/// (index は第2走査後の ipart=8 のまま)。
pub fn queue_appearance_assets(
    input: &AppearanceInput,
    texture_prefix: &str,
    default_eye_path: &str,
    build_detail: &mut dyn FnMut(i32, i8, &str) -> Option<String>,
    normal_name: &mut dyn FnMut(&str) -> String,
    convert_path: &mut dyn FnMut(&str) -> String,
    events: &mut Vec<BuildEvent>,
) {
    let age = input.age_value.round() as i8;
    match &input.eyes_texture {
        Some(name) => events.push(BuildEvent::Queue(format!("{texture_prefix}{name}"))),
        None => events.push(BuildEvent::Queue(default_eye_path.to_string())),
    }
    if let Some(hair) = input.hair_model {
        events.push(BuildEvent::ProcessModel(hair));
        events.push(BuildEvent::Queue(format!("{texture_prefix}{}", input.hair_texture)));
        events.push(BuildEvent::LoadMesh(hair, 9));
    }
    if let Some(head) = &input.head_texture {
        events.push(BuildEvent::Queue(head.clone()));
    }
    for ipart in 0..8usize {
        if ipart == 6 || ipart == 7 {
            continue;
        }
        let (model, texture_name) = match &input.parts[ipart] {
            None => continue,
            Some(v) => v,
        };
        let _ = model;
        let shader_index = if ipart == 0 || ipart == 1 { 14 } else { 1 };
        let mut texture_path = format!("{texture_prefix}{texture_name}");
        events.push(BuildEvent::Queue(texture_path.clone()));
        if ipart == 0 && age >= 0 {
            if let Some(detail) = build_detail(input.sex, age, texture_name) {
                texture_path = detail.clone();
                events.push(BuildEvent::Queue(detail));
            }
        }
        let normal = normal_name(&texture_path);
        events.push(BuildEvent::Queue(normal));
        if input.texturing_enabled && shader_index == 14 {
            let skin = convert_path(&texture_path);
            events.push(BuildEvent::Queue(skin));
        }
    }
    for ipart in 0..8usize {
        if let Some((model, _)) = &input.parts[ipart] {
            events.push(BuildEvent::ProcessModel(*model));
            events.push(BuildEvent::LoadMesh(*model, ipart as u32));
            events.push(BuildEvent::LoadTask(*model, ipart as u32));
        }
    }
    for part in &input.head_parts {
        if let Some(model) = part {
            events.push(BuildEvent::ProcessModel(*model));
            events.push(BuildEvent::LoadMesh(*model, 8));
            events.push(BuildEvent::LoadTask(*model, 8));
        }
    }
}

/// 原典 0x0059a350: ノード情報のダンプ行を生成する。
/// 先行ダンプ (シーム) の後、基底名 (シーム)、8つの bool 行
/// ("bForceBaseMorph = %s" 等、書式は正典リテラル)、
/// "fLastTime = %0.3f"、actor ポインタ行 (書式はシーム)、
/// actor があれば "pActor->iFormID = %08X"、
/// "spAnimationData = %08X" の順に追加する。
/// アニメーションがあれば、式 15・修正 17・音素 16 の各値について
/// 最大値 (3.4028234663852886e+38) と違うものだけを
/// 名前テーブル (シーム) と値整形 (シーム) で追加する。
pub struct DumpNodeInput {
    /// bool 群 (forceBaseMorph, fixedNormals, animationUpdate,
    /// rotatedLastUpdate, applyRotationToParent, usingLoResHead,
    /// playerCharacter, inDialogue)
    pub flags: [bool; 8],
    /// 最終時刻
    pub last_time: f32,
    /// actor のフォーム ID (あれば)
    pub actor_form_id: Option<u32>,
    /// actor ポインタ値 (書式シームへ渡す)
    pub actor_ptr: usize,
    /// アニメーションポインタ値
    pub animation_ptr: usize,
    /// 式の値 15 個 (アニメーションがある場合)
    pub expressions: Option<[f32; 15]>,
    /// 修正の値 17 個
    pub modifiers: Option<[f32; 17]>,
    /// 音素の値 16 個
    pub phonemes: Option<[f32; 16]>,
}

/// 原典 0x0059a350 本体 (上記コメント参照)。
pub fn dump_node_lines(
    input: &DumpNodeInput,
    base_name: &str,
    actor_line: &dyn Fn(usize) -> String,
    name_of: &dyn Fn(u8, usize) -> String,
    format_value: &dyn Fn(&str, f32) -> String,
    out: &mut Vec<String>,
) {
    out.push(base_name.to_string());
    const FLAG_NAMES: [&str; 8] = [
        "bForceBaseMorph", "bFixedNormals", "bAnimationUpdate", "bRotatedLastUpdate",
        "bApplyRotationToParent", "bUsingLoResHead", "bIAmPlayerCharacter", "bIAmInDialogue",
    ];
    for (name, flag) in FLAG_NAMES.iter().zip(input.flags.iter()) {
        out.push(format!("{} = {}", name, if *flag { "true" } else { "false" }));
    }
    out.push(format!("fLastTime = {:.3}", input.last_time));
    out.push(actor_line(input.actor_ptr));
    if let Some(form_id) = input.actor_form_id {
        out.push(format!("pActor->iFormID = {:08X}", form_id));
    }
    out.push(format!("spAnimationData = {:08X}", input.animation_ptr));
    if let (Some(expressions), Some(modifiers), Some(phonemes)) =
        (&input.expressions, &input.modifiers, &input.phonemes)
    {
        for (i, value) in expressions.iter().enumerate() {
            if *value != f32::MAX {
                out.push(format_value(&name_of(0, i), *value));
            }
        }
        for (k, value) in modifiers.iter().enumerate() {
            if *value != f32::MAX {
                out.push(format_value(&name_of(1, k), *value));
            }
        }
        for (b, value) in phonemes.iter().enumerate() {
            if *value != f32::MAX {
                out.push(format_value(&name_of(2, b), *value));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mesh_variant_fallback_ends_loop() {
        let input = MeshVariantInput {
            has_form: true,
            model_path: "m.nif".into(),
            texture_path: "t.dds".into(),
            file_found: [false, true],
            geometry: [None, None],
            has_texture: false,
            has_typed_property: false,
            has_property0: true,
        };
        let mut derive_calls = Vec::new();
        let mut derive = |kind: u8, name: &str, i: i32| {
            derive_calls.push((kind, i));
            format!("{name}:{kind}:{i}")
        };
        let mut load_args = Vec::new();
        let mut load = |index: u32| {
            load_args.push(index);
            Some((5u32, false))
        };
        let mut events = Vec::new();
        build_mesh_variants(&input, false, &mut derive, &mut load, &mut events);
        // i=0 で見つからず -1 で作り直し、i=2 化して 1 回で終わる。
        // loader へ渡す index は正典どおり変更前の 0 (旧形は 2 で落ちる)
        assert_eq!(derive_calls, vec![(0, 0), (1, 0), (0, -1), (1, -1)]);
        assert_eq!(load_args, vec![0]);
        assert!(events.contains(&BuildEvent::Attach(0, 5)));
    }

    #[test]
    fn appearance_skips_parts_6_7() {
        let mut parts: [Option<(u32, String)>; 8] = Default::default();
        parts[0] = Some((1, "a.dds".into()));
        parts[6] = Some((6, "skip.dds".into()));
        let input = AppearanceInput {
            age_value: 20.0,
            eyes_texture: None,
            hair_model: None,
            hair_texture: String::new(),
            head_texture: None,
            parts,
            texturing_enabled: true,
            sex: 0,
            head_parts: vec![],
        };
        let mut detail = |_: i32, _: i8, _: &str| None;
        let mut normal = |s: &str| format!("{s}_n");
        let mut convert = |s: &str| format!("{s}_s");
        let mut events = Vec::new();
        queue_appearance_assets(&input, "tex\\", "default_eye", &mut detail, &mut normal, &mut convert, &mut events);
        assert!(events.contains(&BuildEvent::Queue("default_eye".to_string())));
        assert!(!events.iter().any(|e| matches!(e, BuildEvent::Queue(p) if p.contains("skip"))));
        // パーツ0 は index14 なので変換パスもキューされる
        assert!(events.contains(&BuildEvent::Queue("tex\\a.dds_s".to_string())));
    }

    #[test]
    fn dump_lines_skip_max_values() {
        let mut expressions = [f32::MAX; 15];
        expressions[0] = 0.5;
        let input = DumpNodeInput {
            flags: [true, false, true, false, true, false, true, false],
            last_time: 1.25,
            actor_form_id: Some(0xabc),
            actor_ptr: 0,
            animation_ptr: 0x1234,
            expressions: Some(expressions),
            modifiers: Some([f32::MAX; 17]),
            phonemes: Some([f32::MAX; 16]),
        };
        let actor_line = |_: usize| "pActor = 00000000".to_string();
        let name_of = |kind: u8, i: usize| format!("n{kind}:{i}");
        let format_value = |name: &str, v: f32| format!("{name}={v}");
        let mut out = Vec::new();
        dump_node_lines(&input, "base", &actor_line, &name_of, &format_value, &mut out);
        assert_eq!(out[1], "bForceBaseMorph = true");
        assert_eq!(out[9], "fLastTime = 1.250");
        assert!(out.contains(&"pActor->iFormID = 00000ABC".to_string()));
        assert!(out.contains(&"spAnimationData = 00001234".to_string()));
        assert!(out.contains(&"n0:0=0.5".to_string()));
        assert_eq!(out.len(), 14);
    }
}
