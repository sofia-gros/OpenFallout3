//! B028 ドラフト: ストリーム補助と単体シェーダ材質ライブラリ (原典トレース準拠の下書き)。
//! 検証は後段フェーズで行う。本モジュールは合格を主張しない。
//! 保留行: 2 つのデストラクタ行は prep 指定の保留のため実装しない。

/// テクスチャ取得の転送: 同名の下位関数へそのまま委譲する。
pub fn stream_get_texture(name: &str, events: &mut Vec<String>) -> String {
    events.push(format!("forward_get_texture:{}", name));
    name.to_string()
}

/// オブジェクト登録の転送: ポインタを非 const 化し、第 2 引数 0 で下位を呼ぶ。
pub fn register_object_forward(object_token: u32, events: &mut Vec<String>) {
    events.push(format!("register_object:{}:0", object_token));
}

/// スレッド登録器のモデル (最大 16 スレッド)。
#[derive(Clone, Debug, Default)]
pub struct ThreadRegistry {
    /// 登録済みスレッド数。
    pub num_threads: usize,
    /// スレッドごとのスタック確保サイズ。
    pub stack_sizes: Vec<usize>,
    /// スレッドごとのスレッド ID。
    pub thread_ids: Vec<u32>,
}

impl ThreadRegistry {
    /// スレッド登録: クリティカルセクション内で、16 未満ならメモリ文脈
    /// スコープ (16) を作り、ルータを "bhkTaskletThread" とフラグ 1 で初期化し、
    /// ポインタコールバックを処理し、0x5000 バイトのスタックを確保して
    /// 現在位置・開始・終了 (= 開始 + 0x5000) を設定し、現スレッド ID を記録して
    /// 数を増やす。最後にセクションを離れる。
    pub fn register_thread(&mut self, current_thread_id: u32, events: &mut Vec<String>) {
        events.push("enter_critical_section".to_string());
        if self.num_threads < 16 {
            events.push("mem_context_scope:16".to_string());
            events.push("init_thread_router:bhkTaskletThread:1".to_string());
            events.push("handle_pointer:router".to_string());
            self.stack_sizes.push(0x5000);
            self.thread_ids.push(current_thread_id);
            self.num_threads += 1;
        }
        events.push("leave_critical_section".to_string());
    }
}

/// グローバル登録器への転送。
pub fn register_thread_global(registry: &mut ThreadRegistry, current_thread_id: u32, events: &mut Vec<String>) {
    registry.register_thread(current_thread_id, events);
}

/// ワールド生成情報の初期値モデル。一部のフィールドはバイナリ定数由来で
/// トレースに値が無いため 0 のシームとして残す (名前付きで明示)。
#[derive(Clone, Debug, Default)]
pub struct WorldCreationInfo {
    /// バイト +0x29 (既知: 0)。
    pub b_29: u8,
    /// バイト +0x28 (既知: 3)。
    pub b_28: u8,
    /// バイト +0xa7 (既知: 0)。
    pub b_a7: u8,
    /// フィールド +0x54 (バイナリ定数由来、シーム)。
    pub f_54: f32,
    /// フィールド +0x24 (バイナリ定数由来、シーム)。
    pub f_24: f32,
    /// 4 成分ベクトル (バイナリ定数由来、シーム)。
    pub vec: [f32; 4],
    /// バイト +0xd1 (バイナリ定数由来、シーム)。
    pub b_d1: u8,
    /// フィールド +0x68 (バイナリ定数由来、シーム)。
    pub f_68: f32,
}

impl WorldCreationInfo {
    /// 初期化: 基底初期化の後、既知の代入 (b_29 = 0、b_a7 = 0、b_28 = 3) を
    /// トレース順に行う。残りは定数シームとして 0 のまま残す (部分着地)。
    pub fn new() -> Self {
        Self { b_29: 0, b_a7: 0, b_28: 3, ..Default::default() }
    }
}

/// シェーダライブラリ記述のモデル (名称列を持つ)。
#[derive(Clone, Debug, Default)]
pub struct LibraryDesc {
    /// シェーダ名称列。件数がそのまま総数になる。
    pub names: Vec<String>,
}

/// ライブラリ列を走査する工場のモデル。
#[derive(Clone, Debug, Default)]
pub struct ShaderFactory {
    /// ライブラリ記述列 (None はライブラリ無し)。
    pub libraries: Vec<Option<LibraryDesc>>,
}

/// 最初のシェーダ取得: 工場の先頭ライブラリから始め、記述が空なら
/// 次のライブラリへ進み (位置は 0 に戻す)、空でない記述があれば
/// その位置 0 の名称を返す。無ければ None。
pub fn first_shader(factory: &ShaderFactory) -> Option<String> {
    let mut lib_index = 0usize;
    let mut current = factory.libraries.first();
    let mut desc = current.and_then(|l| l.as_ref());
    while let Some(d) = desc {
        if !d.names.is_empty() {
            break;
        }
        lib_index += 1;
        current = factory.libraries.get(lib_index);
        desc = current.and_then(|l| l.as_ref());
    }
    let d = desc?;
    if d.names.is_empty() {
        return None;
    }
    Some(d.names[0].clone())
}

/// シェーダ反復子のモデル。
#[derive(Clone, Debug, Default)]
pub struct ShaderIterator {
    /// 現在のライブラリ番号 (None は無し)。
    pub library_index: Option<usize>,
    /// 現在のライブラリ内位置。
    pub position: usize,
}

impl ShaderIterator {
    /// 次のシェーダ: 現在のライブラリまで工場を進め、位置を 1 つ進める。
    /// 記述があり、その件数が位置より大ならその名称を返す。そうでなければ
    /// 次のライブラリへ進み位置を 0 に戻して繰り返す。尽きたら None。
    pub fn next_shader(&mut self, factory: &ShaderFactory) -> Option<String> {
        let mut lib_index = self.library_index?;
        // 現在のライブラリが工場の走査位置と一致するまで進める (モデルでは同値)。
        self.position += 1;
        loop {
            let desc = factory.libraries.get(lib_index).and_then(|l| l.as_ref());
            if let Some(d) = desc {
                if d.names.len() > self.position {
                    return Some(d.names[self.position].clone());
                }
            }
            lib_index += 1;
            if lib_index >= factory.libraries.len() && factory.libraries.get(lib_index).is_none() {
                self.library_index = None;
                return None;
            }
            self.library_index = Some(lib_index);
            self.position = 0;
            if factory.libraries.get(lib_index).is_none() {
                self.library_index = None;
                return None;
            }
        }
    }
}

/// インデックスでシェーダ名を引く: ライブラリを順に走査し、累積件数が
/// インデックスを超えたライブラリの (インデックス - 累積) 番目を返す。
pub fn shader_name_by_index(factory: &ShaderFactory, index: usize) -> Option<String> {
    let mut base = 0usize;
    for lib in &factory.libraries {
        if let Some(desc) = lib {
            let count = desc.names.len();
            if count + base > index {
                return Some(desc.names[index - base].clone());
            }
            base += count;
        }
    }
    None
}

/// 材質総数: 工場が無ければ 0 (呼び出し側で None を渡す)、
/// 各ライブラリ記述の件数を合計する。
pub fn total_materials(factory: Option<&ShaderFactory>) -> usize {
    let factory = match factory {
        Some(f) => f,
        None => return 0,
    };
    let mut total = 0usize;
    for lib in &factory.libraries {
        if let Some(desc) = lib {
            total += desc.names.len();
        }
    }
    total
}

/// グローバル材質の破棄: あれば破棄呼び出し (引数 1) を行い、空にする。
pub fn destroy_global_material(global: &mut Option<u32>, events: &mut Vec<String>) {
    if let Some(m) = *global {
        events.push(format!("destroy_material:{}:1", m));
    }
    *global = None;
}

/// 単体シェーダ材質ライブラリの初期化モデル。
#[derive(Clone, Debug, Default)]
pub struct SingleShaderMaterialLibrary {
    /// フィールド _c。
    pub c: u32,
    /// フィールド _d。
    pub d: u32,
}

impl SingleShaderMaterialLibrary {
    /// 初期化: 名称を文字列表へ登録し、基底初期化シームを呼び、
    /// 登録結果が空文字列トークンでなければ参照を減らす。
    /// 最後に _c と _d を 0 にする。
    pub fn initialize(&mut self, registered_token: u32, empty_token: u32, events: &mut Vec<String>) {
        events.push("add_string:NiSingleShaderMaterialLibrary".to_string());
        events.push("base_init".to_string());
        if registered_token != empty_token {
            events.push("decrement_string_ref".to_string());
        }
        self.c = 0;
        self.d = 0;
    }
}

/// 名前で材質を引く: 固定文字列のハンドルを取り、検索または生成 (引数 1) へ渡す。
pub fn material_by_name(handle_token: u32, events: &mut Vec<String>) -> u32 {
    events.push(format!("find_or_create:{}:1", handle_token));
    handle_token
}

#[cfg(test)]
mod tests {
    use super::*;

    fn factory() -> ShaderFactory {
        ShaderFactory {
            libraries: vec![
                Some(LibraryDesc { names: vec![] }),
                Some(LibraryDesc { names: vec!["A".into(), "B".into()] }),
                Some(LibraryDesc { names: vec!["C".into()] }),
            ],
        }
    }

    #[test]
    fn first_shader_skips_empty() {
        assert_eq!(first_shader(&factory()), Some("A".to_string()));
    }

    #[test]
    fn name_by_index_accumulates() {
        let f = factory();
        assert_eq!(shader_name_by_index(&f, 0), Some("A".to_string()));
        assert_eq!(shader_name_by_index(&f, 2), Some("C".to_string()));
        assert_eq!(shader_name_by_index(&f, 3), None);
    }

    #[test]
    fn total_materials_counts() {
        assert_eq!(total_materials(Some(&factory())), 3);
        assert_eq!(total_materials(None), 0);
    }

    #[test]
    fn register_thread_caps_at_16() {
        let mut r = ThreadRegistry::default();
        let mut ev = vec![];
        for i in 0..17 {
            r.register_thread(i, &mut ev);
        }
        assert_eq!(r.num_threads, 16);
        assert_eq!(r.stack_sizes[0], 0x5000);
    }

    #[test]
    fn world_info_known_fields() {
        let w = WorldCreationInfo::new();
        assert_eq!((w.b_29, w.b_a7, w.b_28), (0, 0, 3));
    }

    #[test]
    fn iterator_advances_within_library() {
        let f = factory();
        let mut it = ShaderIterator { library_index: Some(1), position: 0 };
        assert_eq!(it.next_shader(&f), Some("B".to_string()));
        assert_eq!(it.next_shader(&f), Some("C".to_string()));
        assert_eq!(it.next_shader(&f), None);
    }
}
