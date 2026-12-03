//! # ロードオーダー (プラグイン読み込み順序) と FormID 名前空間解決
//!
//! Fallout 3 本体は `Fallout3.esm` 単体ではなく、TES4 ヘッダーの `MAST`
//! 一覧で宣言されたマスター群とユーザープラグイン (`.esp`) を「ロード
//! オーダー」と呼ばれる順序で読み込み、後から読み込まれたファイルの
//! レコードが先行ファイルの同 FormID レコードを上書き (override) する。
//! 本モジュールはその順序の決定・マスター依存の検証・FormID の
//! ローカル空間から全体空間への変換を担う。
//!
//! FormID の最上位バイトは「モジュールインデックス」であり、各ファイル
//! の中では自ファイルの `MAST` 一覧 (0..n-1) と自ファイル自身 (n) を指す。
//! 全体空間ではロードオーダー上の位置を指すため、ファイル間で値が
//! 変わる。本モジュールの [`LoadOrder::globalize`] がその変換を行う。
//! 例外として、公式データには n を超える最上位バイトを持つレコードが
//! 6 件実在し (各 DLC の CreatorQuest 等)、本体はそれらを保持ファイル
//! 自身のレコードとして扱うため、変換でも自ファイルへ倒す。
//!
//! 参照元: `references/openmw/components/esm4/reader.hpp` (MAST 走査)、
//! 本体バイナリの TES4 読み込み挙動 (Ghidra project `fallout3`)、
//! xEdit の override 意味論 (後勝ち) を相互確認に使用。

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::reader::EsmReader;
use crate::types::FormId;

/// GOTY 標準の DLC 解放順 (同順位の場合の決定用タイブレーカー)。
/// 全 DLC は `Fallout3.esm` のみに依存するため、この順序は本体の
/// ランチャーが提示する標準順と一致する。
const CANONICAL_ORDER: [&str; 6] = [
    "fallout3.esm",
    "anchorage.esm",
    "thepitt.esm",
    "brokensteel.esm",
    "pointlookout.esm",
    "zeta.esm",
];

/// 1 プラグインファイルのメタ情報 (TES4 ヘッダー由来)。
#[derive(Clone, Debug, PartialEq)]
pub struct PluginInfo {
    /// ファイル名 (例: `Anchorage.esm`)。名前照合は大文字小文字を区別しない。
    pub file_name: String,
    /// ファイルの絶対パス。
    pub path: PathBuf,
    /// TES4 `MAST` 一覧。順序がそのままローカルモジュールインデックスに対応する。
    pub masters: Vec<String>,
    /// TES4 レコードフラグ bit0 (ESM フラグ)。マスターとして扱われる側。
    pub is_master: bool,
}

impl PluginInfo {
    /// パスから TES4 ヘッダーだけを読んでメタ情報を構築する。
    pub fn from_path(path: &Path) -> io::Result<Self> {
        let reader = EsmReader::open(path)?;
        let file_name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        Ok(Self {
            file_name,
            path: path.to_path_buf(),
            masters: reader.header.masters.clone(),
            is_master: reader.header_record.is_esm(),
        })
    }
}

/// 検証済みロードオーダー。`plugins()[i]` のモジュールインデックスは `i`。
#[derive(Clone, Debug, Default)]
pub struct LoadOrder {
    plugins: Vec<PluginInfo>,
    /// 小文字化ファイル名 → ロードオーダー位置。
    index_by_name: HashMap<String, usize>,
}

impl LoadOrder {
    /// 与えられた順序でロードオーダーを構築し、マスター依存を検証する。
    ///
    /// 検証内容: ファイル名の重複禁止 / 各ファイルの全マスターが
    /// そのファイルより前に現れること。本体は依存を満たさない
    /// プラグインを読み込まないため、違反はエラーとして通知する。
    pub fn new(plugins: Vec<PluginInfo>) -> io::Result<Self> {
        let mut index_by_name = HashMap::new();
        for (i, p) in plugins.iter().enumerate() {
            let key = p.file_name.to_ascii_lowercase();
            if index_by_name.insert(key, i).is_some() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("プラグインファイル名が重複しています: {}", p.file_name),
                ));
            }
        }
        for (i, p) in plugins.iter().enumerate() {
            for m in &p.masters {
                match index_by_name.get(&m.to_ascii_lowercase()) {
                    Some(&mi) if mi < i => {}
                    _ => {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!(
                                "{} のマスター {} がロードオーダー上で先行していません",
                                p.file_name, m
                            ),
                        ));
                    }
                }
            }
        }
        Ok(Self {
            plugins,
            index_by_name,
        })
    }

    /// 明示されたパスの順序そのままでロードオーダーを構築する。
    pub fn from_paths(paths: &[PathBuf]) -> io::Result<Self> {
        let mut plugins = Vec::with_capacity(paths.len());
        for p in paths {
            plugins.push(PluginInfo::from_path(p)?);
        }
        Self::new(plugins)
    }

    /// データディレクトリ内の `.esm` / `.esp` を全て発見し、本体の規則で
    /// 順序付けする: マスター (ESM フラグ) が先、依存マスターが被依存
    /// ファイルより前、同順位では GOTY 標準順 → ファイル名順。
    pub fn discover(data_dir: &Path) -> io::Result<Self> {
        let mut found = Vec::new();
        for entry in fs::read_dir(data_dir)? {
            let entry = entry?;
            let path = entry.path();
            let is_plugin = path
                .extension()
                .map(|e| {
                    let e = e.to_string_lossy().to_ascii_lowercase();
                    e == "esm" || e == "esp"
                })
                .unwrap_or(false);
            if is_plugin {
                found.push(PluginInfo::from_path(&path)?);
            }
        }

        // 依存トポロジカル順序: 「全マスターが配置済み」のものから、
        // (ESM フラグ降順, 標準順順位, 名前) の最小キーのものを選ぶ。
        let mut placed: Vec<PluginInfo> = Vec::with_capacity(found.len());
        let mut placed_names: std::collections::HashSet<String> = Default::default();
        let mut remaining = found;
        while !remaining.is_empty() {
            let mut best: Option<usize> = None;
            let mut best_key: Option<(u8, usize, String)> = None;
            for (i, p) in remaining.iter().enumerate() {
                let ready = p
                    .masters
                    .iter()
                    .all(|m| placed_names.contains(&m.to_ascii_lowercase()));
                if !ready {
                    continue;
                }
                let key = (
                    if p.is_master { 0u8 } else { 1u8 },
                    canonical_rank(&p.file_name),
                    p.file_name.to_ascii_lowercase(),
                );
                if best_key.as_ref().map(|k| &key < k).unwrap_or(true) {
                    best = Some(i);
                    best_key = Some(key);
                }
            }
            match best {
                Some(i) => {
                    let p = remaining.remove(i);
                    placed_names.insert(p.file_name.to_ascii_lowercase());
                    placed.push(p);
                }
                None => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "マスター依存を解決できません (不足または循環)",
                    ));
                }
            }
        }
        Self::new(placed)
    }

    /// プラグイン総数。
    pub fn len(&self) -> usize {
        self.plugins.len()
    }

    /// 空かどうか。
    pub fn is_empty(&self) -> bool {
        self.plugins.is_empty()
    }

    /// 順序付きプラグイン一覧。
    pub fn plugins(&self) -> &[PluginInfo] {
        &self.plugins
    }

    /// ファイル名 (大文字小文字不問) からロードオーダー位置を引く。
    pub fn index_of(&self, file_name: &str) -> Option<usize> {
        self.index_by_name
            .get(&file_name.to_ascii_lowercase())
            .copied()
    }

    /// `plugin` 番目のファイル内でのローカル FormID を全体空間の
    /// FormID へ変換する。
    ///
    /// ローカル最上位バイトが `MAST` 件数未満ならその位置のマスター、
    /// それ以上なら自ファイルを指す。件数ちょうどが通常の自ファイル
    /// 参照だが、公式 GOTY データには件数を超える値が実在する
    /// (Anchorage.esm / Zeta.esm の `0x02000801` = 各 DLC の
    /// CreatorQuest、Fallout3.esm の REFR `0x013C8D6D` 等、全 6 件)。
    /// これらは開発時のマスター構成の名残であり、本体はそれらを
    /// 保持ファイル自身のレコードとして読み込む (保持しないと
    /// Anchorage と Zeta の CreatorQuest が全体空間で衝突し、
    /// 両 DLC が同時に成立しない)。よって範囲外は自ファイルへ倒す。
    pub fn globalize(&self, plugin: usize, local: FormId) -> Option<FormId> {
        let info = self.plugins.get(plugin)?;
        let top = (local.0 >> 24) as usize;
        let low = local.0 & 0x00FF_FFFF;
        let target = if top < info.masters.len() {
            self.index_of(&info.masters[top])?
        } else {
            plugin
        };
        Some(FormId(((target as u32) << 24) | low))
    }

    /// 全体空間 FormID の所有プラグイン位置 (最上位バイトの解釈)。
    pub fn origin_of(&self, global: FormId) -> Option<usize> {
        let top = (global.0 >> 24) as usize;
        if top < self.plugins.len() {
            Some(top)
        } else {
            None
        }
    }
}

/// GOTY 標準順での順位 (一覧に無いファイルは最後尾)。
fn canonical_rank(file_name: &str) -> usize {
    let lower = file_name.to_ascii_lowercase();
    CANONICAL_ORDER
        .iter()
        .position(|c| *c == lower)
        .unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plugin(name: &str, masters: &[&str], is_master: bool) -> PluginInfo {
        PluginInfo {
            file_name: name.to_string(),
            path: PathBuf::from(name),
            masters: masters.iter().map(|s| s.to_string()).collect(),
            is_master,
        }
    }

    fn goty_order() -> LoadOrder {
        LoadOrder::new(vec![
            plugin("Fallout3.esm", &[], true),
            plugin("Anchorage.esm", &["Fallout3.esm"], true),
            plugin("ThePitt.esm", &["Fallout3.esm"], true),
            plugin("BrokenSteel.esm", &["Fallout3.esm"], true),
        ])
        .unwrap()
    }

    #[test]
    fn test_globalize_self_and_master_refs() {
        let order = goty_order();
        // Fallout3.esm (index 0, マスター無し): 自ファイル参照は不変。
        assert_eq!(
            order.globalize(0, FormId(0x0000_1234)),
            Some(FormId(0x0000_1234))
        );
        // Anchorage.esm (index 1, masters=[Fallout3]): 自ファイル (top=1) は
        // 全体でも 1。Fallout3 参照 (top=0) も不変。
        assert_eq!(
            order.globalize(1, FormId(0x0100_00AB)),
            Some(FormId(0x0100_00AB))
        );
        assert_eq!(
            order.globalize(1, FormId(0x0000_00AB)),
            Some(FormId(0x0000_00AB))
        );
        // BrokenSteel.esm (index 3): 自ファイルのローカル top=1 は全体 3 へ。
        assert_eq!(
            order.globalize(3, FormId(0x0100_00CD)),
            Some(FormId(0x0300_00CD))
        );
        // MAST 件数を超える top は自ファイルへ倒す (公式データの
        // CreatorQuest 0x02000801 と同じ形状)。
        assert_eq!(
            order.globalize(3, FormId(0x0200_0801)),
            Some(FormId(0x0300_0801))
        );
        // プラグイン位置そのものが範囲外なら None。
        assert_eq!(order.globalize(9, FormId(0x0000_0001)), None);
    }

    #[test]
    fn test_master_must_precede_dependent() {
        // マスターが後ろにある順序は検証で落ちる。
        let bad = LoadOrder::new(vec![
            plugin("Anchorage.esm", &["Fallout3.esm"], true),
            plugin("Fallout3.esm", &[], true),
        ]);
        assert!(bad.is_err());
        // 存在しないマスターも落ちる。
        let missing = LoadOrder::new(vec![plugin("Mod.esp", &["Nope.esm"], false)]);
        assert!(missing.is_err());
        // 重複ファイル名も落ちる。
        let dup = LoadOrder::new(vec![
            plugin("Fallout3.esm", &[], true),
            plugin("fallout3.ESM", &[], true),
        ]);
        assert!(dup.is_err());
    }

    #[test]
    fn test_esp_loads_after_its_master() {
        let order = LoadOrder::new(vec![
            plugin("Fallout3.esm", &[], true),
            plugin("House.esp", &["Fallout3.esm"], false),
        ])
        .unwrap();
        // ESP (index 1) の自ファイル参照は top=1 で全体と一致する。
        assert_eq!(
            order.globalize(1, FormId(0x0100_0007)),
            Some(FormId(0x0100_0007))
        );
        assert_eq!(order.origin_of(FormId(0x0100_0007)), Some(1));
        assert_eq!(order.origin_of(FormId(0x0900_0007)), None);
    }
}
