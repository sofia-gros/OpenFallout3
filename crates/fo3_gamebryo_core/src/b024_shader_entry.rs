//! # 深度ステンシルバッファとシェーダエントリ
//!
//! 深度ステンシルバッファの生成、スタンドインシェーダの解放、
//! シェーダエントリの検索／生成を実装する。

use crate::b024_shader_material::ShaderRef;

/// 深度ステンシルバッファ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DepthStencilBuffer {
    /// 幅。
    pub width: u32,
    /// 高さ。
    pub height: u32,
}

/// 深度ステンシルバッファを生成する。
///
/// 画素形式の種別が 15 でなければ失敗。バッファを作って幅と高さを入れ、
/// レンダラデータ生成（シーム）が失敗したら破棄して失敗を返す。
pub fn create_depth_stencil_buffer(
    width: u32,
    height: u32,
    format_kind: u32,
    samples: u32,
    create_renderer_data: &dyn Fn(&DepthStencilBuffer, u32) -> bool,
) -> Option<DepthStencilBuffer> {
    if format_kind != 15 {
        return None;
    }
    let buffer = DepthStencilBuffer { width, height };
    if !create_renderer_data(&buffer, samples) {
        return None;
    }
    Some(buffer)
}

/// スタンドインシェーダ保持（手動管理でなければ解放対象）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StandInShader {
    /// 手動管理かどうか。
    pub manual: bool,
    /// 保持するシェーダ。
    pub shader: Option<ShaderRef>,
}

impl StandInShader {
    /// シェーダを解放する。
    ///
    /// 手動管理なら何もしない。そうでなければ保持シェーダの参照を減らし、
    /// 0 になったら破棄（シーム）し、保持を空にする。
    pub fn release_shader(&mut self, destroy: &mut dyn FnMut()) {
        if !self.manual {
            if let Some(shader) = &mut self.shader {
                if shader.dec_ref() == 0 {
                    destroy();
                }
                self.shader = None;
            }
        }
    }
}

/// シェーダエントリ。
#[derive(Clone, Debug, PartialEq)]
pub struct ShaderEntry {
    /// 名前。
    pub name: String,
    /// フラグ。
    pub flag: bool,
}

/// シェーダエントリを検索し、無ければ生成する。
///
/// 検索（シーム）が既存の位置を返せばそれを返し、
/// そうでなければ新規エントリを追加してその位置を返す。
pub fn find_or_create_shader_entry(
    entries: &mut Vec<ShaderEntry>,
    name: &str,
    flag: bool,
    lookup: &dyn Fn(&str) -> Option<usize>,
) -> usize {
    if let Some(index) = lookup(name) {
        return index;
    }
    entries.push(ShaderEntry {
        name: name.to_string(),
        flag,
    });
    entries.len() - 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depth_stencil_requires_format_15() {
        assert!(create_depth_stencil_buffer(64, 64, 14, 0, &|_, _| true).is_none());
        let buffer = create_depth_stencil_buffer(64, 32, 15, 0, &|_, _| true).expect("ok");
        assert_eq!((buffer.width, buffer.height), (64, 32));
        assert!(create_depth_stencil_buffer(64, 64, 15, 0, &|_, _| false).is_none());
    }

    #[test]
    fn release_shader_respects_manual_flag() {
        let mut stand = StandInShader {
            manual: false,
            shader: Some(ShaderRef {
                filename_id: 1,
                ref_count: 1,
            }),
        };
        let mut destroyed = 0;
        stand.release_shader(&mut || destroyed += 1);
        assert_eq!(destroyed, 1);
        assert!(stand.shader.is_none());
        let mut manual = StandInShader {
            manual: true,
            shader: Some(ShaderRef {
                filename_id: 1,
                ref_count: 1,
            }),
        };
        manual.release_shader(&mut || destroyed += 1);
        assert_eq!(destroyed, 1);
        assert!(manual.shader.is_some());
    }

    #[test]
    fn find_or_create_entry() {
        let mut entries: Vec<ShaderEntry> = Vec::new();
        let first = find_or_create_shader_entry(&mut entries, "a.fx", true, &|_| None);
        assert_eq!(first, 0);
        let existing = entries.iter().position(|e| e.name == "a.fx");
        let again = find_or_create_shader_entry(&mut entries, "a.fx", true, &|_| existing);
        assert_eq!(again, 0);
        assert_eq!(entries.len(), 1);
    }
}
