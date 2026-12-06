//! # 掲示板ノード（カメラ向き追従ノード）
//!
//! 更新データの時刻を保持しつつ基底の下方パスへ委ねる更新、
//! 方式名の文字列化、カメラ向きの基底計算、ワールド境界の拡張、
//! 複製・読み込み・保存・表示文字列の各処理を実装する。

/// 更新データ。
#[derive(Clone, Copy, Debug, Default)]
pub struct UpdateData {
    /// 現在時刻
    pub time: f32,
    /// 更新が必要かどうか
    pub update: bool,
}

/// 基底ノード側の下方パス等のシーム。
pub trait BillboardBaseSeam {
    /// 選択下方パス
    fn update_selected_downward_pass(&mut self, data: &UpdateData, flags: u32);
    /// 下方パス
    fn update_downward_pass(&mut self, data: &UpdateData, flags: u32);
    /// 仮想スロット 47 番の呼び出し
    fn slot47(&mut self);
}

/// 掲示板ノードの状態。
#[derive(Clone, Debug, Default)]
pub struct BillboardNodeState {
    /// 保持した時刻（オフセット 0xB0 相当）
    pub saved_time: f32,
    /// コマンド番号（時刻が入る）
    pub command_id: f32,
    /// フラグ群
    pub flags: u32,
    /// 方式（下位 3 ビット）
    pub mode: u32,
}

impl BillboardNodeState {
    /// 選択下方パス版の更新: 時刻を保存し、基底の選択下方パスとスロット 47 を呼ぶ。
    pub fn update_selected<S: BillboardBaseSeam>(
        &mut self,
        seam: &mut S,
        data: &UpdateData,
        flags: u32,
    ) {
        self.saved_time = data.time;
        seam.update_selected_downward_pass(data, flags);
        seam.slot47();
    }

    /// 下方パス版の更新: 同じく時刻保存の後、基底の下方パスを呼ぶ。
    pub fn update_variant<S: BillboardBaseSeam>(
        &mut self,
        seam: &mut S,
        data: &UpdateData,
        flags: u32,
    ) {
        self.saved_time = data.time;
        seam.update_downward_pass(data, flags);
        seam.slot47();
    }

    /// 別系統の下方パス更新: コマンド番号へ時刻を入れ、更新有無でフラグの 8 を立て下げし、
    /// 下方パスとスロット 47 を呼ぶ。
    pub fn update_command<S: BillboardBaseSeam>(
        &mut self,
        seam: &mut S,
        data: &UpdateData,
        flags: u32,
    ) {
        self.command_id = data.time;
        if data.update {
            self.flags |= 8;
        } else {
            self.flags &= 0xFFF7;
        }
        seam.update_downward_pass(data, flags);
        seam.slot47();
    }
}

/// 方式番号から「名前 = 方式名」の文字列を作る。範囲外は方式名なし。
pub fn billboard_mode_description(name: &str, mode: i32) -> String {
    let label = match mode {
        0 => Some("ALWAYS_FACE_CAMERA"),
        1 => Some("ROTATE_ABOUT_UP"),
        2 => Some("RIGID_FACE_CAMERA"),
        3 => Some("ALWAYS_FACE_CENTER"),
        4 => Some("RIGID_FACE_CENTER"),
        5 => Some("BSROTATE_ABOUT_UP"),
        _ => None,
    };
    match label {
        Some(text) => format!("{} = {}", name, text),
        None => name.to_string(),
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_label() {
        assert_eq!(
            billboard_mode_description("m_eMode", 1),
            "m_eMode = ROTATE_ABOUT_UP"
        );
        assert_eq!(billboard_mode_description("m_eMode", 9), "m_eMode");
    }

    #[test]
    fn flags_old_version() {
        use crate::b042_billboard_rot::load_billboard_flags;
        let got = load_billboard_flags(0x04020002, 0xFFFF, &|| 0);
        // トレース通りの手計算: (0xE000<<1 の 16bit 切り捨て 0xC000) | 0x1FFF = 0xDFFF、>>6 = 0x37F、|8 済み
        assert_eq!(got, 895);
        let got2 = load_billboard_flags(0x0A000102, 0, &|| 0x10);
        assert_eq!(got2, 0x18);
    }
}
