//! 共通シーム型。未モデル化のタイル特性アクセスを名前つきトレイトとして分離する。

/// タイル特性（float/bool）の読み書きシーム。
pub trait TileProps {
    fn get_f32(&mut self, id: u32) -> f32;
    fn set_f32(&mut self, id: u32, value: f32, notify: bool);
    fn get_bool(&mut self, id: u32) -> bool;
}

/// ハイライト表示用タイルのシーム（子タイル解決・ペア設定・再描画）。
pub trait HighlightTile {
    /// 特性 ID で子タイルを解決する。
    fn child(&mut self, trait_id: u32) -> &mut dyn HighlightTile;
    /// (種別, 対象ハンドル, 参照元特性 ID) のペア設定。
    fn set_pair(&mut self, kind: u32, target: usize, src_id: u32);
    /// 再描画呼び出し。
    fn refresh(&mut self, arg: i32);
    /// float 特性の設定。
    fn set_f32(&mut self, id: u32, value: f32, notify: bool);
}
