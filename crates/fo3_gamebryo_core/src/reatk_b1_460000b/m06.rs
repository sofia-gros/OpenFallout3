//! m06: 0x00464e60, 0x00468dd0, 0x0046f930, 0x0047a660, 0x00472220 の下書き。

// ---------- 0x00464e60 ----------

/// 0x00464e60 の seam 群。next_x/next_y は原典で複数回呼ばれ、その都度値を
/// 返す可能性があるため、呼び出し順序そのものがトレースの一部。
pub struct CornerSeams {
    /// 原点の取得。
    pub get_origin: Box<dyn FnMut() -> [f32; 2]>,
    /// 座標オブジェクトの初期化 seam。
    pub touch: Box<dyn FnMut()>,
    /// X 方向のグリッド位置。
    pub next_x: Box<dyn FnMut() -> i32>,
    /// Y 方向のグリッド位置。
    pub next_y: Box<dyn FnMut() -> i32>,
}

/// 0x00464e60: 原点を加算し、コーナー座標（グリッド位置 << 12）との一致を
/// 原典の順序で判定して分類値を返す。
pub fn corner_classify(x: f32, y: f32, seams: &mut CornerSeams) -> i32 {
    let origin = (seams.get_origin)();
    (seams.touch)();
    let x = x + origin[0];
    let y = y + origin[1];
    let x0 = ((seams.next_x)() << 12) as f32;
    let y0 = ((seams.next_y)() << 12) as f32;
    let x1 = (((seams.next_x)() + 1) << 12) as f32;
    let y0again = ((seams.next_y)() << 12) as f32;
    let x0again = ((seams.next_x)() << 12) as f32;
    let y1 = (((seams.next_y)() + 1) << 12) as f32;
    let x1again = (((seams.next_x)() + 1) << 12) as f32;
    let y1again = (((seams.next_y)() + 1) << 12) as f32;
    if x == x0 && y == y0 {
        9
    } else if x == x1 && y == y0again {
        10
    } else if x == x0again && y == y1 {
        5
    } else if x == x1again && y == y1again {
        6
    } else if x == x0 {
        1
    } else if x == x1 {
        2
    } else if y == y0 {
        8
    } else if y == y1again {
        4
    } else {
        0
    }
}

// ---------- 0x00468dd0 ----------

/// 0x00468dd0 の初期化対象構造体（コンストラクタ相当）。
pub struct InitStruct {
    /// 点0。
    pub p0: [f32; 3],
    /// 点1。
    pub p1: [f32; 3],
    /// 整数点（ゼロ点のビットパターン）。
    pub p2: [i32; 3],
    /// 点60（最終的に (1,1,1)）。
    pub p60: [f32; 3],
    /// フィールド 0x38。
    pub f38: f32,
    /// フィールド 0x3c。
    pub f3c: f32,
    /// フィールド 0x40。
    pub f40: f32,
    /// フィールド 0x44。
    pub f44: f32,
    /// フィールド 0x4c。
    pub f4c: f32,
    /// フィールド 0x54。
    pub f54: f32,
    /// フィールド 0x58。
    pub f58: f32,
    /// フィールド 0x5c。
    pub f5c: f32,
    /// フィールド 0x24。
    pub i24: i32,
    /// フィールド 0x28。
    pub i28: i32,
    /// フィールド 0x2c。
    pub i2c: i32,
    /// フィールド 0x30。
    pub i30: i32,
    /// フィールド 0x34。
    pub i34: i32,
    /// フィールド 0x48。
    pub i48: i32,
    /// フィールド 0x50。
    pub i50: i32,
    /// フィールド 0x6c。
    pub i6c: i32,
    /// バイト 0x70。
    pub b70: bool,
    /// バイト 0x71。
    pub b71: bool,
    /// バイト 0x72。
    pub b72: bool,
    /// バイト 0x73。
    pub b73: bool,
    /// バイト 0x74。
    pub b74: bool,
    /// バイト 0x75。
    pub b75: bool,
    /// バイト 0x76。
    pub b76: bool,
    /// バイト 0x77。
    pub b77: bool,
    /// バイト 0x78。
    pub b78: bool,
    /// バイト 0x79。
    pub b79: bool,
}

impl InitStruct {
    /// 0x00468dd0: 原典の代入列どおりに既定値を設定する。
    /// 定数 15.0 / 16.0 は原典コメントで同定済み。
    pub fn new() -> Self {
        Self {
            p0: [0.0; 3],
            p1: [0.0; 3],
            p2: [0; 3],
            p60: [1.0, 1.0, 1.0],
            f38: 0.0,
            f3c: 0.0,
            f40: 0.0,
            f44: 0.0,
            f4c: 0.0,
            f54: 4.0,
            f58: 15.0,
            f5c: 16.0,
            i24: 0,
            i28: 0,
            i2c: 0,
            i30: 0,
            i34: -1,
            i48: 0,
            i50: 0,
            i6c: 0,
            b70: false,
            b71: false,
            b72: true,
            b73: false,
            b74: true,
            b75: false,
            b76: false,
            b77: false,
            b78: false,
            b79: false,
        }
    }
}

impl Default for InitStruct {
    fn default() -> Self {
        Self::new()
    }
}

// ---------- 0x0046f930 ----------

/// 0x0046f930 の seam 群。
pub struct PreloadSeams {
    /// フォーム総数。
    pub count: Box<dyn Fn() -> usize>,
    /// テーブルエントリの取得（副作用のみ）。
    pub fetch_entry: Box<dyn FnMut(usize)>,
    /// インデックスからフォームを引く。
    pub form_at: Box<dyn FnMut(usize) -> Option<usize>>,
    /// フォームの文字列長。
    pub form_len: Box<dyn Fn(usize) -> usize>,
    /// フォームのパス文字列。
    pub form_path: Box<dyn Fn(usize) -> String>,
    /// オブジェクトの読み込み（パス, 0, 1, 0, 0, 0）。
    pub load: Box<dyn FnMut(&str, i32, i32, i32, i32, i32) -> Option<usize>>,
    /// 特殊オブジェクト判定。
    pub is_special: Box<dyn Fn(usize) -> bool>,
    /// ノードへのキャスト。
    pub cast: Box<dyn Fn(usize) -> usize>,
    /// テーブルエントリのトークン。
    pub table_entry: Box<dyn Fn(usize) -> usize>,
    /// 処理本体（ノード, エントリ, 0, 0）。
    pub process: Box<dyn FnMut(usize, usize, i32, i32)>,
    /// 解放（パス, 1, 1）。
    pub release: Box<dyn FnMut(&str, i32, i32)>,
}

/// 0x0046f930: 全フォームを順に辿り、文字列長が正のものだけ
/// "Meshes\" 前置で読み込み、特殊でなければ処理し、解放する。
pub fn preload_all(seams: &mut PreloadSeams) {
    let n = (seams.count)();
    for i in 0..n {
        (seams.fetch_entry)(i);
        if let Some(form) = (seams.form_at)(i) {
            if (seams.form_len)(form) > 0 {
                let path = format!("Meshes\\{}", (seams.form_path)(form));
                if let Some(object) = (seams.load)(&path, 0, 1, 0, 0, 0) {
                    if !(seams.is_special)(object) {
                        let node = (seams.cast)(object);
                        let entry = (seams.table_entry)(i);
                        (seams.process)(node, entry, 0, 0);
                    }
                    (seams.release)(&path, 1, 1);
                }
            }
        }
    }
}

// ---------- 0x0047a660 ----------

/// 0x0047a660 の seam 群。
pub struct QuadSeams {
    /// ライティングオブジェクトの付加。
    pub attach_lighting: Box<dyn FnMut()>,
}

/// 生成される四角形。
pub struct Quad {
    /// 頂点（4件）。
    pub verts: [[f32; 3]; 4],
    /// 頂点色（4件）。
    pub colors: [[f32; 4]; 4],
    /// フラグ（4件）。
    pub flags: [u8; 4],
}

/// 0x0047a660: 一辺 size の四角形を作る。頂点は (-s,-s), (-s,s), (s,s),
/// (s,-s)（z=0）、色は全て引数、フラグは全て 1。lighting なら付加処理を行う。
pub fn make_quad(size: f32, color: [f32; 4], lighting: bool, seams: &mut QuadSeams) -> Quad {
    let neg = -size;
    let quad = Quad {
        verts: [
            [neg, neg, 0.0],
            [neg, size, 0.0],
            [size, size, 0.0],
            [size, neg, 0.0],
        ],
        colors: [color; 4],
        flags: [1; 4],
    };
    if lighting {
        (seams.attach_lighting)();
    }
    quad
}

// ---------- 0x00472220 ----------

/// アクターのフォーム情報。
pub struct ActorForm {
    /// 種別バイト。
    pub type_id: u8,
    /// 標準モデルトークン。
    pub model: usize,
    /// 代替元トークン。
    pub alt: Option<usize>,
    /// 代替モデルトークン。
    pub alt_model: usize,
}

/// アクター。
pub struct Actor {
    /// 自身のトークン。
    pub id: usize,
    /// 現在のフォームインデックス。
    pub form: Option<usize>,
    /// 現在のモデルトークン。
    pub model: Option<usize>,
    /// 現在のシーントークン。
    pub scene: Option<usize>,
}

/// 0x00472220 の seam 群。
pub struct ActorSeams {
    /// シーンの切り離し。
    pub detach: Box<dyn FnMut(usize)>,
    /// キュー経由かどうか。
    pub use_queue: Box<dyn Fn() -> bool>,
    /// シーンの後片付け。
    pub cleanup: Box<dyn FnMut(usize)>,
    /// キューへの登録。
    pub queue: Box<dyn FnMut(usize)>,
    /// モデルのパス取得。
    pub model_path: Box<dyn Fn(usize) -> String>,
    /// ローダへの読み込み依頼。
    pub load: Box<dyn FnMut(&str, bool, bool)>,
    /// 特殊アクターの検索（引数 1 → 0 の順に呼ばれる）。
    pub lookup_actor: Box<dyn Fn(i32) -> usize>,
}

impl Actor {
    /// 0x00472220: 種別 0x28 のフォームを設定する。同フォームでシーンが
    /// あれば無動作。シーンがあれば切り離して読み込み直し、モデルを差し替える。
    /// 特殊アクターで代替元があれば代替モデルを使う。
    pub fn set_form(&mut self, form_idx: usize, forms: &[ActorForm], seams: &mut ActorSeams) {
        let form = &forms[form_idx];
        if form.type_id != 0x28 {
            return;
        }
        if self.form == Some(form_idx) && self.scene.is_some() {
            return;
        }
        if let Some(scene) = self.scene {
            (seams.detach)(scene);
            if !(seams.use_queue)() {
                (seams.cleanup)(scene);
            } else {
                (seams.queue)(scene);
            }
            let path = (seams.model_path)(self.model.unwrap_or(0));
            (seams.load)(&path, true, true);
            self.scene = None;
        }
        self.form = None;
        self.model = None;
        let mut model = form.model;
        if ((seams.lookup_actor)(1) == self.id || (seams.lookup_actor)(0) == self.id)
            && form.alt.is_some()
        {
            model = form.alt_model;
        }
        self.model = Some(model);
        self.form = Some(form_idx);
    }
}
