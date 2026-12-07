//! B054: Havok エージェント機械のバイトストリーム/セクタモデル (台帳 G031 00a2b910 / 00a2c5b0)。
//! 正典の機械は解析済みヘッダ列ではなく、セクタ (512 バイト、実効 496 バイト) 内の
//! 生バイト列を前方コピーしながら新しいキー列とマージする。本モジュールはその
//! バイトレイアウト・型・外部呼び出しシームを定義し、機械本体は
//! b054_havok_agent_core、1n 版は b054_havok_agent_1n、Nm 版は b054_havok_agent_nm に置く。
//! 一致基準は計算トレース。別 VA の関数 (生成/破棄/処理/分離法線/掃除、形状取得、
//! フィルタ、溶接、掃引変換の補間、TIM 情報計算) は名前付きシームとして明示する。

use glam::{Mat4, Vec4};

pub use crate::b054_havok_agent_entry::*;

/// セクタ全体のバイト数 (正典 SECTOR_SIZE)。
pub const SECTOR_SIZE: usize = 512;
/// セクタの実効容量 (正典 NET_SECTOR_SIZE = 512 - 16)。
pub const NET_SECTOR_SIZE: usize = SECTOR_SIZE - 16;
/// 次エントリが現セクタに収まるかの判定で差し引く余裕 (正典 MAX_MEMORY_INCREASE)。
pub const MAX_MEMORY_INCREASE: i32 = 80;
/// エントリ先頭 4 バイト: コマンド/種別/接触点数/サイズ。
pub const ENTRY_HEADER_SIZE: usize = 4;
/// キーペアまで含む機械エントリのサイズ (4 + 4 + 4)。
pub const MACHINE_ENTRY_SIZE: usize = 12;
/// パディング付きエントリのサイズ (機械エントリ + 4 バイトのパディング)。
pub const PADDED_ENTRY_SIZE: usize = 16;
/// TIM エントリのサイズ (機械エントリ + 時刻 4 + 分離法線 16)。
pub const TIM_ENTRY_SIZE: usize = 32;
/// 無効な形状キー (正典の初期キャッシュ値)。
pub const INVALID_SHAPE_KEY: u32 = 0xffff_ffff;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AgentStreamCommand {
    CallAgent,
    Call,
    CallFlipped,
    CallWithTimFlipped,
    CallWithTim,
    Null,
    End,
    Other(u8),
}

impl AgentStreamCommand {
    /// 正典のストリームコマンド列挙の値: NULL=0, END=1, CALL=2, CALL_FLIPPED=3,
    /// CALL_WITH_TIM=4, CALL_WITH_TIM_FLIPPED=5, CALL_AGENT=6。
    pub fn from_byte(b: u8) -> Self {
        match b {
            0 => Self::Null,
            1 => Self::End,
            2 => Self::Call,
            3 => Self::CallFlipped,
            4 => Self::CallWithTim,
            5 => Self::CallWithTimFlipped,
            6 => Self::CallAgent,
            other => Self::Other(other),
        }
    }

    /// バイト値へ戻す。
    pub fn to_byte(self) -> u8 {
        match self {
            Self::Null => 0,
            Self::End => 1,
            Self::Call => 2,
            Self::CallFlipped => 3,
            Self::CallWithTim => 4,
            Self::CallWithTimFlipped => 5,
            Self::CallAgent => 6,
            Self::Other(v) => v,
        }
    }
}


/// 衝突ボディのモデル: 形状種別・形状キー・変換・親ボディ。
/// 子形状へ差し替えた複製ボディは親として元のボディを保持する。
#[derive(Clone, Debug)]
pub struct AgentBody {
    pub shape_type: u8,
    pub shape_key: u32,
    pub transform: Mat4,
    pub parent: Option<Box<AgentBody>>,
}

impl Default for AgentBody {
    fn default() -> Self {
        Self { shape_type: 0, shape_key: 0, transform: Mat4::IDENTITY, parent: None }
    }
}

impl AgentBody {
    /// 形状種別と形状キーを差し替える (正典 setShape の要素)。
    pub fn set_shape(&mut self, shape_type: u8, shape_key: u32) {
        self.shape_type = shape_type;
        self.shape_key = shape_key;
    }

    /// 親ボディを返す (親が無い場合は自分自身)。
    pub fn parent_body(&self) -> AgentBody {
        match &self.parent {
            Some(p) => (**p).clone(),
            None => self.clone(),
        }
    }
}

/// 処理入力 (正典の処理入力構造体のモデル)。機械は入力のコピーを取り、
/// body_b (Nm 版では body_a も) を子形状用複製へ差し替えてから回す。
#[derive(Clone, Debug)]
pub struct AgentProcessInput {
    pub body_a: AgentBody,
    pub body_b: AgentBody,
    /// T1 時点の距離 (TIM 処理直前にだけ設定される)。
    pub dist_at_t1: f32,
    /// PPU セクタと SPU セクタのオフセット差 (反転コピーでそのまま写る)。
    pub offset_ppu_minus_spu: i32,
    /// 線形 TIM 情報 (xyz が線形分、w が角度分)。
    pub linear_tim_info: Vec4,
    /// A から見た B の相対変換。
    pub a_tb: Mat4,
    pub start_time: f32,
    pub end_time: f32,
    pub tolerance: f32,
    pub min_separation: f32,
    pub use_continuous_physics: bool,
    pub create_predictive_agents: bool,
}

impl Default for AgentProcessInput {
    fn default() -> Self {
        Self {
            body_a: AgentBody::default(),
            body_b: AgentBody::default(),
            dist_at_t1: 0.0,
            offset_ppu_minus_spu: 0,
            linear_tim_info: Vec4::ZERO,
            a_tb: Mat4::IDENTITY,
            start_time: 0.0,
            end_time: 0.0,
            tolerance: 0.0,
            min_separation: 0.0,
            use_continuous_physics: false,
            create_predictive_agents: false,
        }
    }
}

/// 基本入力ビュー (分離法線関数へ渡る、時刻補間済み入力のモデル)。
#[derive(Clone, Debug, Default)]
pub struct Agent3InputView {
    pub body_a: AgentBody,
    pub body_b: AgentBody,
    pub a_tb: Mat4,
}

/// 時刻補間用の一時ボディ対 (正典の一時構造体: ボディ2つと変換2つ)。
#[derive(Clone, Debug, Default)]
pub struct AgentBodyTemp {
    pub body_a: AgentBody,
    pub body_b: AgentBody,
    pub trans_a: Mat4,
    pub trans_b: Mat4,
}

/// 接触点のモデル: 反転処理を受けた回数だけを数える。
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct AgentContactPoint {
    pub flip_count: u32,
}

/// 衝突時刻情報のモデル: 反転で法線 xyz が neg3 され、キャッシュ反転が切り替わる。
#[derive(Clone, Copy, Debug)]
pub struct AgentToiInfo {
    pub time: f32,
    pub normal: Vec4,
    pub cache_flipped: bool,
}

impl Default for AgentToiInfo {
    fn default() -> Self {
        Self { time: 0.0, normal: Vec4::ZERO, cache_flipped: false }
    }
}

impl AgentToiInfo {
    /// 正典 ToiInfo::flip の要素: 法線の neg3 とキャッシュ反転。
    pub fn flip(&mut self) {
        self.normal = Vec4::new(-self.normal.x, -self.normal.y, -self.normal.z, self.normal.w);
        self.cache_flipped = !self.cache_flipped;
    }
}

/// 潜在接触の集合 (1n 版の溶接前段)。先頭より後ろに要素があるかが判定条件。
#[derive(Clone, Debug, Default)]
pub struct AgentPotentialContacts {
    pub contacts: Vec<(usize, usize)>,
    pub representatives: Vec<usize>,
}

impl AgentPotentialContacts {
    /// 1件でも潜在接触が積まれているか。
    pub fn has_any(&self) -> bool {
        !self.contacts.is_empty()
    }
}

/// 処理出力のモデル。
#[derive(Clone, Debug, Default)]
pub struct AgentProcessOutput {
    pub toi: AgentToiInfo,
    pub contact_points: Vec<AgentContactPoint>,
    pub potential_contacts: Option<AgentPotentialContacts>,
}

impl AgentProcessOutput {
    /// 1n 版の反転後処理: 新規接触点へ setFlipped 相当の反転印を付ける。
    pub fn flip_new_contacts_set_flipped_style(&mut self, old_len: usize) {
        for point in &mut self.contact_points[old_len..] {
            point.flip_count += 1;
        }
    }

    /// Nm 版の反転後処理: 新規接触点へ flip 相当の反転印を付ける。
    pub fn flip_new_contacts_flip_style(&mut self, old_len: usize) {
        for point in &mut self.contact_points[old_len..] {
            point.flip_count += 1;
        }
    }
}

/// セクタ: 512 バイトのうち先頭 16 バイトが管理領域、残り 496 バイトがデータ。
#[derive(Clone, Debug)]
pub struct AgentSector {
    pub bytes_allocated: u32,
    pub data: [u8; NET_SECTOR_SIZE],
}

impl Default for AgentSector {
    fn default() -> Self {
        Self { bytes_allocated: 0, data: [0; NET_SECTOR_SIZE] }
    }
}

impl AgentSector {
    /// 実効容量 (正典 getCapacity)。
    pub fn capacity(&self) -> i32 {
        NET_SECTOR_SIZE as i32
    }
}

/// エージェント種別の対称性 (正典の対称性列挙: 対称 / 非対称 / 非対称かつ反転)。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AgentSymmetry {
    Symmetric,
    NotSymmetric,
    NotSymmetricAndFlipped,
}

/// ディスパッチャと環境への外部呼び出しシーム群。すべて別 VA の関数であり、
/// 機械本体は呼び出し順序と引数だけを正典通りに組み立てる。
#[allow(clippy::too_many_arguments)]
pub trait AgentDispatcher {
    /// 子形状の取得 (container: 0 = A 側, 1 = B 側)。戻り値は形状種別。
    fn child_shape(&mut self, container: u8, key: u32) -> u8;
    /// 1n 版フィルタ: B 側キーに対する衝突可否。
    fn collision_enabled_1n(&mut self, input: &AgentProcessInput, key_b: u32) -> bool;
    /// Nm 版フィルタ: 両キーに対する衝突可否。
    fn collision_enabled_nm(&mut self, input: &AgentProcessInput, key_a: u32, key_b: u32) -> bool;
    /// エージェント種別の決定。
    fn agent_type(&mut self, type_a: u8, type_b: u8, predictive: bool) -> u8;
    /// エージェント種別の対称性。
    fn symmetry(&mut self, agent_type: u8) -> AgentSymmetry;
    /// 分離法線関数の有無。
    fn has_sep_normal_func(&mut self, agent_type: u8) -> bool;
    /// 生成関数: エントリ先頭からのスライスを受け、確定したエントリサイズを返す。
    fn create(&mut self, input: &AgentProcessInput, entry: &mut [u8]) -> usize;
    /// 破棄関数: 読み側エントリのバイト列とエージェントデータ開始オフセットを受ける。
    fn destroy(&mut self, entry: &[u8], agent_data_offset: usize);
    /// 処理関数: エントリ先頭からのスライスを受け、確定したエントリサイズを返す。
    /// sep_normal が Some のときは TIM エントリの分離法線フィールドへの参照。
    fn process(
        &mut self,
        input: &mut AgentProcessInput,
        entry: &mut [u8],
        sep_normal: Option<&mut Vec4>,
        output: &mut AgentProcessOutput,
    ) -> usize;
    /// 掃除関数: エントリ先頭からのスライスを受け、確定したエントリサイズを返す。
    fn cleanup(&mut self, entry: &mut [u8]) -> usize;
    /// 分離法線関数: 補間済み入力ビューとエントリを受け、分離法線を書き出す。
    fn sep_normal(
        &mut self,
        input: &Agent3InputView,
        entry: &[u8],
        separating_normal_out: &mut Vec4,
    );
    /// 旧式エージェント (CALL_AGENT) の処理: エージェント識別子と両ボディを受ける。
    fn process_agent(
        &mut self,
        agent_id: u64,
        body_a: &AgentBody,
        body_b: &AgentBody,
        output: &mut AgentProcessOutput,
    );
    /// TIM 情報計算 (掃引変換ユーティリティ): 戻り値は xyz 線形分 + w 角度分。
    fn calc_tim_info(&mut self, body_a: &AgentBody, body_b: &AgentBody, dt: f32) -> Vec4;
    /// 開始時刻へ補間した掃引変換 (掃引変換ユーティリティの lerp2 の変換部分)。
    fn swept_transform_at_start(&mut self, body: &AgentBody) -> Mat4;
    /// 溶接処理 (1n 版の後処理)。
    fn weld(&mut self, input: &AgentProcessInput, output: &mut AgentProcessOutput);
}

/// dot4xyz1: x*x + y*y + z*z + 相手の w (正典の要素、そのままの順序)。
pub fn dot4xyz1(v: Vec4, a: Vec4) -> f32 {
    v.x * a.x + v.y * a.y + v.z * a.z + a.w
}

/// dot3: xyz 同士の内積。
pub fn dot3(v: Vec4, a: Vec4) -> f32 {
    v.x * a.x + v.y * a.y + v.z * a.z
}

/// 入力の反転コピーを作る (正典 flipInput の要素): ボディ入替、線形 TIM 情報の
/// neg3、相対変換の逆変換。dist_at_t1 は正典でもコピーされないため 0 のまま。
pub fn flip_process_input(input: &AgentProcessInput) -> AgentProcessInput {
    let mut out = input.clone();
    out.body_a = input.body_b.clone();
    out.body_b = input.body_a.clone();
    out.linear_tim_info = Vec4::new(
        -input.linear_tim_info.x,
        -input.linear_tim_info.y,
        -input.linear_tim_info.z,
        input.linear_tim_info.w,
    );
    out.a_tb = input.a_tb.inverse();
    out.dist_at_t1 = 0.0;
    out
}

/// 開始時刻の入力を一時ボディで組み立てる (正典 initInputAtTime の要素):
/// 両ボディの掃引変換を開始時刻へ補間し、一時ボディへ親ボディの形状を引き継ぎ、
/// 相対変換 = transA の逆 × transB を作る。
pub fn init_input_at_time(
    input: &AgentProcessInput,
    temp: &mut AgentBodyTemp,
    disp: &mut dyn AgentDispatcher,
) -> Agent3InputView {
    temp.trans_a = disp.swept_transform_at_start(&input.body_a);
    temp.trans_b = disp.swept_transform_at_start(&input.body_b);
    temp.body_a = input.body_a.clone();
    temp.body_a.transform = temp.trans_a;
    temp.body_b = input.body_b.clone();
    temp.body_b.transform = temp.trans_b;
    Agent3InputView {
        body_a: temp.body_a.clone(),
        body_b: temp.body_b.clone(),
        a_tb: temp.trans_a.inverse() * temp.trans_b,
    }
}
