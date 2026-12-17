//! UI 文字列テーブル (`&-sX;` の解決) と systemcolor パレットの型。
//!
//! 文字列の実体は Fallout3.exe 内の文字列テーブルであり、出荷
//! データ (ESM / BSA / loose) のどこにも存在しない (2026-12-17
//! センサスで確定: 全 ESM のバイト走査・全 BSA の展開走査とも
//! ヒットなし)。`strings_data` はその exe テーブルを VM 上の
//! 検証コピーから全数転写したものである (生成方法は
//! `strings_data` の doc と STRING-TABLE-REPORT.md 参照)。
//!
//! 本モジュールは解決の「型と意味論」だけを持ち、評価器
//! (`eval::Evaluator`) は従来どおり `HashMap` を参照する。
//! 提示器は `StringTable::canonical()` を作り、`as_map()` を
//! `EvalEnv::strings` へ渡すのが標準の接続方法である。

use std::collections::HashMap;

use super::strings_data::UI_STRING_TABLE;

/// `&-sX;` 参照の解決表。キーは `sX` (XML の `&-` と `;` を除いた形)。
#[derive(Clone, Debug, Default)]
pub struct StringTable {
    values: HashMap<String, String>,
}

impl StringTable {
    /// exe 転写の正規テーブル (1,079 件) を構築する。
    pub fn canonical() -> Self {
        let mut values = HashMap::with_capacity(UI_STRING_TABLE.len());
        for (k, v) in UI_STRING_TABLE {
            values.insert((*k).to_string(), (*v).to_string());
        }
        Self { values }
    }

    /// 空の表 (テスト・フォールバック用)。
    pub fn empty() -> Self {
        Self::default()
    }

    /// キーで引く。キーは `sX` 形式そのまま (大文字小文字を区別する。
    /// 原典テーブルも完全一致で引く前提であり、出荷 XML 側の
    /// 綴り揺れ `&-sOK;` / `&-squit;` は解決されない — 実測事実
    /// として STRING-TABLE-REPORT.md に記録)。
    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(|s| s.as_str())
    }

    /// テキスト中の `&-sX;` 参照を全て置換する (未知の参照は
    /// そのまま残す)。意味論は `eval::resolve_string_refs` と同一。
    pub fn resolve(&self, text: &str) -> String {
        super::eval::resolve_string_refs(text, &self.values)
    }

    /// 評価器互換の内部マップへの参照 (`EvalEnv::strings` 用)。
    pub fn as_map(&self) -> &HashMap<String, String> {
        &self.values
    }

    /// 提示器側の上書きを重ねる (コード供給の差し替えがある場合。
    /// 上書き側が勝つ)。
    pub fn overlay(&mut self, other: &HashMap<String, String>) {
        for (k, v) in other {
            self.values.insert(k.clone(), v.clone());
        }
    }

    /// 収録件数。
    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

/// systemcolor 名 → RGB (0..1) のパレット。
///
/// 評価器は従来どおり `HashMap` (キーは小文字名) を参照する。
/// 本型は名前の正規化と比較なし引きの意味論を 1 箇所に寄せる
/// ためのもので、実値の組み立ては `fo3_engine::menu_strings`
/// (INI 既定値からの構築) が担う。
#[derive(Clone, Debug, Default)]
pub struct SystemPalette {
    colors: HashMap<String, [f32; 3]>,
}

impl SystemPalette {
    /// 小文字キーのマップから構築する。
    pub fn from_map(colors: HashMap<String, [f32; 3]>) -> Self {
        Self { colors }
    }

    /// 色名で引く。`&hudmain;` の実体名・大文字小文字の揺れを
    /// 吸収する (出荷 XML は `&hudmain;` / `&HUDMain;` / `&Pipboy;`
    /// 等を混用する)。`nosystemcolor` は白として原典描画側
    /// (render) が直接扱うため本型の対象外。
    pub fn get(&self, name: &str) -> Option<[f32; 3]> {
        self.colors.get(&name.to_lowercase()).copied()
    }

    /// 評価器互換の内部マップへの参照 (`EvalEnv::palette` 用)。
    pub fn as_map(&self) -> &HashMap<String, [f32; 3]> {
        &self.colors
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_table_spot_values() {
        let t = StringTable::canonical();
        assert_eq!(t.len(), 1079);
        // 実機写真で確定済みの値 (S-GUI-8 の従来確定分と一致)。
        assert_eq!(t.get("sEnterName"), Some("Enter character name."));
        // exe 実値: 写真の "OK" は大文字フォントの描画形であり、
        // テーブル値は "Ok" (STRING-TABLE-REPORT.md 参照)。
        assert_eq!(t.get("sOk"), Some("Ok"));
        assert_eq!(t.get("sVatsAiming"), Some("Aiming"));
        assert_eq!(t.get("sInventoryCaps"), Some("Caps"));
        assert_eq!(t.get("sPCMenuHintE"), Some("E)"));
        // 出荷 XML の綴り揺れは完全一致では解決されない (実測)。
        assert_eq!(t.get("sOK"), None);
        assert_eq!(t.get("squit"), None);
        assert_eq!(t.get("sQuit"), Some("Quit"));
    }

    #[test]
    fn resolve_replaces_refs_and_keeps_unknown() {
        let t = StringTable::canonical();
        assert_eq!(t.resolve("&-sAccept; / &-sCancel;"), "Accept / Cancel");
        assert_eq!(t.resolve("&-sNoSuchKey;"), "&-sNoSuchKey;");
        assert_eq!(t.resolve("plain"), "plain");
    }

    #[test]
    fn palette_lookup_is_case_insensitive() {
        let mut m = HashMap::new();
        m.insert("hudmain".to_string(), [0.102, 1.0, 0.502]);
        let p = SystemPalette::from_map(m);
        assert_eq!(p.get("HUDMain"), Some([0.102, 1.0, 0.502]));
        assert_eq!(p.get("hudmain"), Some([0.102, 1.0, 0.502]));
        assert_eq!(p.get("terminal"), None);
    }
}
