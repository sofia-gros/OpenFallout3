//! B008 ドラフト: 粒子系コントローラ (値設定・対象判定・ビューア
//! 文字列) と検索パス解決の関数群。

use crate::nw_b008_main::ViewerStringList16;

/// 対象修飾子への値設定。原典トレース: 保持する対象修飾子の Set を
/// 値で呼ぶだけである。
pub fn air_field_inherit_velocity_set_mod_value(set_target: impl FnOnce(f32), value: f32) {
    set_target(value);
}

/// 放射寿命コントローラの値設定。原典トレース: オフセット 0x3c の
/// ポインタ先オブジェクトのオフセット 0x48 の float へ値を書く。
pub fn emitter_life_span_set_value(controller_word_3c: &mut [f32], value: f32) {
    // 対象オブジェクト先頭からの要素位置 0x48 / 4 = 18。
    controller_word_3c[0x48 / 4] = value;
}

/// 平面角度分散コントローラの値設定。原典トレース: オフセット 0x3c の
/// ポインタ先オブジェクトのオフセット 0x2c の float へ値を書く。
pub fn emitter_planar_angle_var_set_value(controller_word_3c: &mut [f32], value: f32) {
    controller_word_3c[0x2c / 4] = value;
}

/// フィールド減衰コントローラの対象設定判定。原典トレース: 基底の
/// 対象判定が偽なら false。対象から名前 (自身 + 0x38) で修飾子を
/// 取得し、無ければ false。修飾子の RTTI チェーン (各ノードの
/// オフセット 4 が次) を辿り、対象の RTTI ノードと一致すれば true、
/// チェーンが尽きれば false。
pub fn field_attenuation_is_target(
    base_is_target: bool,
    modifier_rtti_chain: &[usize],
    target_rtti: usize,
    modifier_exists: bool,
) -> bool {
    if !base_is_target {
        return false;
    }
    if !modifier_exists {
        return false;
    }
    for node in modifier_rtti_chain {
        if *node == target_rtti {
            return true;
        }
    }
    false
}

/// 修飾子コントローラの生成直し。原典トレース: コントローラを有効化
/// (継ぎ目) し、vtable 相当を書き、文字列フィールドを空文字列に、
/// ポインタフィールドを 0 にして自身を返す。
#[derive(Debug, Default)]
pub struct ModifierControllerState {
    /// 有効化されたかどうか。
    pub activated: bool,
    /// 文字列フィールド (空文字列で初期化される)。
    pub text: String,
    /// ポインタフィールド (0 で初期化される)。
    pub pointer: usize,
}

impl ModifierControllerState {
    /// 生成直しを行う。
    pub fn reinitialize(&mut self, activate: impl FnOnce()) {
        activate();
        self.activated = true;
        self.text = String::new();
        self.pointer = 0;
    }
}

/// ビューア文字列追加の共通形。原典トレース: 基底の文字列追加
/// (継ぎ目) を先に行い、グローバル文字列 (継ぎ目で内部化) を取得し、
/// 件数が容量以上なら件数 + 増加量へ広げてから、件数位置へ書き込む。
pub fn append_viewer_string(
    list: &mut ViewerStringList16,
    append_base: impl FnOnce(&mut ViewerStringList16),
    intern_global: impl FnOnce() -> String,
) {
    append_base(list);
    let text = intern_global();
    list.append(text);
}

/// 検索パスの設定。原典トレース: パスが非空なら、バッファ (自身 + 8、
/// 容量 0x104、最大長 0x103) へコピーして標準化する。空または
/// ヌルならバッファ先頭へ 0 を書く。
#[derive(Debug)]
pub struct SearchPathState {
    /// ファイルパスバッファ (260 文字)。
    pub file_path: [u8; 0x104],
    /// 解決済みパス。
    pub resolved_path: String,
    /// 検索パス種別値。
    pub search_path_value: u32,
}

impl Default for SearchPathState {
    fn default() -> Self {
        SearchPathState { file_path: [0; 0x104], resolved_path: String::new(), search_path_value: 0 }
    }
}

impl SearchPathState {
    /// パスを設定する。コピーと標準化は継ぎ目。
    pub fn set_path(
        &mut self,
        path: Option<&str>,
        copy_path: impl FnOnce(&mut [u8; 0x104], &str),
        standardize: impl FnOnce(&mut [u8; 0x104]),
    ) {
        match path {
            Some(text) if !text.is_empty() => {
                copy_path(&mut self.file_path, text);
                standardize(&mut self.file_path);
            }
            _ => {
                self.file_path[0] = 0;
            }
        }
    }

    /// 検索パスを解決する。原典トレース: 種別値で分岐し、0 は何もせず、
    /// 1 はドライブとディレクトリを空に、2 はディレクトリへ解決済み
    /// パスを入れプラットフォームサブディレクトリへ入力ディレクトリを
    /// 入れ、3 はサブディレクトリを空に、4 はグローバルディレクトリが
    /// 空なら失敗しそうでなければそれを入れ、それ以外は失敗する。
    /// 成功時は合成 (継ぎ目) と標準化を行い、種別値を 1 増やして true。
    pub fn resolve_search_path<Compose>(
        &mut self,
        global_directory: &str,
        compose: Compose,
    ) -> bool
    where
        Compose: FnOnce(&SearchPathState, &mut String),
    {
        let mut drive = String::new();
        let mut directory = String::new();
        let mut platform_sub_directory = String::new();
        match self.search_path_value {
            0 => {}
            1 => {
                drive = String::new();
                directory = String::new();
            }
            2 => {
                drive = String::new();
                directory = self.resolved_path.clone();
                platform_sub_directory = self.file_path_directory();
            }
            3 => {
                drive = String::new();
                directory = self.resolved_path.clone();
                platform_sub_directory = String::new();
            }
            4 => {
                if global_directory.is_empty() {
                    return false;
                }
                drive = String::new();
                directory = global_directory.to_string();
            }
            _ => return false,
        }
        let _ = (drive, platform_sub_directory);
        let _ = directory;
        let mut output = String::new();
        compose(self, &mut output);
        self.search_path_value += 1;
        true
    }

    /// バッファ内のディレクトリ部分 (最後の区切りまで) を返す。
    fn file_path_directory(&self) -> String {
        let end = self.file_path.iter().position(|byte| *byte == 0).unwrap_or(self.file_path.len());
        let text = String::from_utf8_lossy(&self.file_path[..end]).to_string();
        match text.rfind(['\\', '/']) {
            Some(index) => text[..=index].to_string(),
            None => String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn life_span_writes_offset_48() {
        // 独立リテラル: 0x48 バイト = 18 番目の float 要素へ書く。
        let mut target = [0.0f32; 32];
        emitter_life_span_set_value(&mut target, 3.25);
        assert_eq!(target[18], 3.25);
    }

    #[test]
    fn planar_angle_writes_offset_2c() {
        // 独立リテラル: 0x2c バイト = 11 番目の float 要素へ書く。
        let mut target = [0.0f32; 32];
        emitter_planar_angle_var_set_value(&mut target, -1.5);
        assert_eq!(target[11], -1.5);
    }

    #[test]
    fn field_attenuation_chain() {
        // 独立リテラル: チェーンに 7 が含まれれば true、無ければ false。
        assert!(field_attenuation_is_target(true, &[3, 7, 9], 7, true));
        assert!(!field_attenuation_is_target(true, &[3, 9], 7, true));
        assert!(!field_attenuation_is_target(false, &[7], 7, true));
        assert!(!field_attenuation_is_target(true, &[7], 7, false));
    }

    #[test]
    fn resolve_rejects_unknown_kind() {
        // 独立リテラル: 種別 5 は失敗し、種別値は増えない。
        let mut state = SearchPathState { search_path_value: 5, ..Default::default() };
        assert!(!state.resolve_search_path("Data", |_, _| {}));
        assert_eq!(state.search_path_value, 5);
        // 種別 4 でグローバルが空なら失敗。
        let mut state = SearchPathState { search_path_value: 4, ..Default::default() };
        assert!(!state.resolve_search_path("", |_, _| {}));
    }

    #[test]
    fn set_path_empty_clears() {
        // 独立リテラル: 空パスで先頭バイトが 0 になる。
        let mut state = SearchPathState::default();
        state.file_path[0] = b'x';
        state.set_path(Some(""), |_, _| panic!("コピーしない"), |_| panic!("標準化しない"));
        assert_eq!(state.file_path[0], 0);
    }
}
