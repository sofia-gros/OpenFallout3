//! # キューブマップ源テクスチャ
//!
//! レンダラへのキューブ生成と失敗時の画素データ破棄、等価判定、
//! プログラム生成、6 面画素データの合成、面のリンク、面名からの読み込み、
//! 生成シェル、破棄、バイナリ読み込みを実装する。

/// 参照カウント付き画素データの要約。
#[derive(Clone, Debug, Default)]
pub struct PixelDataInfo {
    /// 幅の列
    pub widths: Vec<u32>,
    /// 高さの列
    pub heights: Vec<u32>,
    /// 形式
    pub format: u32,
    /// ミップレベル数
    pub levels: u32,
    /// 面数（キューブでは 6）
    pub face_count: u32,
}

/// キューブ源の状態。
#[derive(Clone, Debug, Default)]
pub struct CubeSource {
    /// 保持する画素データへの参照
    pub pixels: Option<u64>,
    /// 比較用の数値フィールド 3 件（要素 6・7・8 相当）
    pub compare_fields: [u32; 3],
    /// 比較用のバイトフィールド
    pub compare_byte: u8,
    /// 静的かどうか
    pub is_static: bool,
    /// 面を持つかどうか
    pub has_faces: bool,
    /// 生成後に外す追加参照
    pub extra_ref: Option<u64>,
}

impl CubeSource {
    /// レンダラにキューブ生成を依頼する。
    /// 失敗したら画素データを破棄して偽を返し、成功時も画素データ参照は外して真を返す。
    pub fn create_cube_or_release(
        &mut self,
        renderer_present: bool,
        create_cube: &dyn Fn(&CubeSource) -> bool,
        destroy_pixels: &mut dyn FnMut(u64),
    ) -> bool {
        if renderer_present {
            if !create_cube(self) {
                if let Some(p) = self.pixels.take() {
                    destroy_pixels(p);
                }
                return false;
            }
        }
        if let Some(p) = self.pixels.take() {
            destroy_pixels(p);
        }
        true
    }

    /// 等価判定: 基底判定が通り、比較フィールド 3 件とバイトが一致すれば真。
    pub fn cube_equals(&self, other: &CubeSource, base_matches: bool) -> bool {
        if base_matches
            && self.compare_fields[0] == other.compare_fields[0]
            && self.compare_fields[2] == other.compare_fields[2]
            && self.compare_fields[1] == other.compare_fields[1]
            && self.compare_byte == other.compare_byte
        {
            return true;
        }
        false
    }

    /// 破棄: 画素データ参照を減らして外し、基底破棄シームを呼び、
    /// 削除フラグがあれば解放対象として真を返す。
    pub fn release_cube(&mut self, flags: u32, dec_pixels: &mut dyn FnMut(u64), base_release: &mut dyn FnMut()) -> bool {
        if let Some(p) = self.pixels.take() {
            dec_pixels(p);
        }
        base_release();
        flags & 1 != 0
    }
}

/// シェーダプログラムの保持状態。
#[derive(Clone, Debug, Default)]
pub struct ShaderProgramSlot {
    /// プログラムへの参照
    pub program: Option<u64>,
    /// プログラム名（空文字列が既定の番兵）
    pub program_name: String,
    /// 定義列への参照
    pub defines: Option<u64>,
}

impl ShaderProgramSlot {
    /// プログラムがなく名前が番兵でなければ、工場シームから生成して定義列を手放す。
    pub fn ensure_program_created(
        &mut self,
        sentinel_name: &str,
        create: &dyn Fn(&str, Option<u64>) -> u64,
    ) {
        if self.program.is_none() && self.program_name != sentinel_name {
            let name = self.program_name.clone();
            self.program = Some(create(&name, self.defines));
            self.defines = None;
        }
    }
}

/// 6 面の画素データを 1 つのキューブ画素データへ合成する。
/// 宛先は第 1 面の幅・高さ・形式・レベル数と面数 6 で作り、
/// 各面・各レベルのデータをコピーした後、元面を逆順に解放する。
pub fn build_cube_pixels(
    faces: &[PixelDataInfo; 6],
    copy_data: &mut dyn FnMut(usize, usize, usize),
    release_face: &mut dyn FnMut(usize),
) -> PixelDataInfo {
    let first = &faces[0];
    let created = PixelDataInfo {
        widths: first.widths.clone(),
        heights: first.heights.clone(),
        format: first.format,
        levels: first.levels,
        face_count: 6,
    };
    for face in 0..6 {
        for level in 0..faces[face].levels {
            copy_data(face, level as usize, face);
        }
    }
    for cleanup in (0..6).rev() {
        release_face(cleanup);
    }
    created
}

/// 面リンク: 版が古ければ基底リンクの後、リンク番号が 6 の場合だけ
/// 6 面を読み込んで差し替え、面未設定なら設定シームを呼び、最後に逆順で参照を減らす。
#[allow(clippy::too_many_arguments)]
pub fn link_cube_faces(
    version: u32,
    link_id: u32,
    faces_set: bool,
    base_link: &mut dyn FnMut(),
    loaded_object: &mut dyn FnMut() -> Option<u64>,
    set_faces: &mut dyn FnMut([Option<u64>; 6]),
    dec: &mut dyn FnMut(u64),
    inc: &mut dyn FnMut(u64),
    link_old: &mut dyn FnMut(),
) {
    if version < 0x0A030006 {
        base_link();
        let mut faces: [Option<u64>; 6] = [None; 6];
        if link_id == 6 {
            for face in faces.iter_mut() {
                let obj = loaded_object();
                if *face != obj {
                    if let Some(old) = *face {
                        dec(old);
                    }
                    *face = obj;
                    if let Some(value) = obj {
                        inc(value);
                    }
                }
            }
        }
        if !faces_set {
            set_faces(faces);
        }
        for face in faces.iter().rev() {
            if let Some(value) = face {
                dec(*value);
            }
        }
    } else {
        link_old();
    }
}

/// 名前つき文字列参照の差し替え（番兵文字列は数えない）。
pub fn replace_name_ref(
    slot: &mut String,
    new_name: &str,
    sentinel: &str,
    inc: &mut dyn FnMut(&str),
    dec: &mut dyn FnMut(&str),
) {
    if slot != new_name {
        if new_name != sentinel {
            inc(new_name);
        }
        let old = slot.clone();
        if old != sentinel {
            dec(&old);
        }
        *slot = new_name.to_string();
    }
}

/// 生成シェルの共通初期化結果。
#[derive(Clone, Debug, Default)]
pub struct SpawnedCube {
    /// 値 3 件
    pub values: [u32; 3],
    /// 名前
    pub name: String,
    /// 名前から作る補助値
    pub name_value: u64,
    /// 追加参照（初期化で 0 に戻す対象）
    pub extra_ref: Option<u64>,
    /// 値（生成シェル版で入る）
    pub value: i32,
}

/// 生成シェルを作る: 値を写し、名前参照を差し替え、補助初期化を呼び、
/// 追加参照を外し、全体制御があれば仮想呼び出しと所有者登録を行う。
#[allow(clippy::too_many_arguments)]
pub fn create_spawned_cube(
    allocated: bool,
    values: [u32; 3],
    name: &str,
    sentinel: &str,
    global_enabled: bool,
    owner_accepts: bool,
    inc: &mut dyn FnMut(&str),
    dec: &mut dyn FnMut(&str),
    init_name: &mut dyn FnMut(&mut SpawnedCube),
    virtual_call: &mut dyn FnMut(&SpawnedCube),
) -> Option<SpawnedCube> {
    if !allocated {
        return None;
    }
    let mut shell = SpawnedCube {
        values,
        ..Default::default()
    };
    replace_name_ref(&mut shell.name, name, sentinel, inc, dec);
    init_name(&mut shell);
    shell.extra_ref = None;
    if global_enabled {
        virtual_call(&shell);
        if !owner_accepts {
            return None;
        }
    }
    Some(shell)
}

/// もう一方の生成シェル: 値を写し名前を差し替え、追加値を入れ、
/// レンダラがあればキューブ生成を依頼し、失敗したら破棄してなしを返す。
#[allow(clippy::too_many_arguments)]
pub fn create_spawned_object(
    values: [u32; 3],
    name: &str,
    sentinel: &str,
    value: i32,
    renderer_present: bool,
    create_cube_ok: bool,
    inc: &mut dyn FnMut(&str),
    dec: &mut dyn FnMut(&str),
    init_name: &mut dyn FnMut(&mut SpawnedCube),
) -> Option<SpawnedCube> {
    let mut obj = SpawnedCube {
        values,
        ..Default::default()
    };
    replace_name_ref(&mut obj.name, name, sentinel, inc, dec);
    init_name(&mut obj);
    obj.extra_ref = None;
    obj.value = value;
    if renderer_present && !create_cube_ok {
        return None;
    }
    Some(obj)
}

/// キューブマップ生成: 形式設定を写し、読み込みシームを呼び、
/// 追加参照を外し、レンダラがあり面未設定か生成失敗なら破棄してなしを返す。
pub fn create_cube_map(
    has_faces: bool,
    renderer_present: bool,
    create_cube_ok: bool,
    load: &mut dyn FnMut(&mut CubeSource),
) -> Option<CubeSource> {
    let mut map = CubeSource::default();
    load(&mut map);
    map.extra_ref_clear();
    if renderer_present && (!has_faces || !create_cube_ok) {
        return None;
    }
    Some(map)
}

impl CubeSource {
    /// 追加参照を外す（生成直後の後始末）。
    pub fn extra_ref_clear(&mut self) {
        self.extra_ref = None;
    }
}

/// バイナリ読み込み: 旧版では本体・面生成フラグ・6 つの面名・6 回の状態復元、
/// 面生成と名前解放、列挙 3 件と静的フラグを読み、新版では別経路を呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn load_cube_map_binary(
    version: u32,
    read_flag: &mut dyn FnMut() -> bool,
    read_name: &mut dyn FnMut() -> String,
    reset_state: &mut dyn FnMut(),
    create_faces: &mut dyn FnMut([String; 6]),
    read_enums: &mut dyn FnMut(&mut CubeSource),
    read_static: &mut dyn FnMut() -> bool,
    load_new: &mut dyn FnMut(),
    source: &mut CubeSource,
) {
    if version < 0x0A030006 {
        let create = read_flag();
        let mut names: [String; 6] = Default::default();
        for name in names.iter_mut() {
            *name = read_name();
        }
        // 6 本の参照読み込み（状態復元として表す）
        for _ in 0..6 {
            reset_state();
        }
        if create {
            create_faces(names.clone());
        }
        drop(names);
        read_enums(source);
        source.is_static = read_static();
    } else {
        load_new();
    }
}

/// 面名から 6 面を読み込む処理の骨格。
/// 各名を複写して経路を解決し、開けなければ再試行し、作れたら参照差し替えする。
/// 1 つでも欠ければ全て解放して終わり、全て揃えば合成シームを呼ぶ。
pub fn load_cube_faces_by_name(
    names: &[String; 6],
    open_ok: &dyn Fn(&str, usize) -> bool,
    create: &dyn Fn(&str) -> Option<u64>,
    build: &mut dyn FnMut([Option<u64>; 6]),
    release_all: &mut dyn FnMut(&mut [Option<u64>; 6]),
) {
    let mut results: [Option<u64>; 6] = [None; 6];
    for (idx, name) in names.iter().enumerate() {
        if !open_ok(name, idx) {
            // 再試行しても開けない場合は末尾処理へ。
            if !open_ok(name, idx) {
                if results[idx].is_none() {
                    release_all(&mut results);
                    return;
                }
                continue;
            }
        }
        let created = create(name);
        crate::b042_lod::replace_ref_counted(
            &mut results[idx],
            created,
            &mut |_| {},
            &mut |_| {},
        );
        if results[idx].is_none() {
            release_all(&mut results);
            return;
        }
    }
    build(results);
    release_all(&mut results);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_or_release_failure() {
        let mut source = CubeSource {
            pixels: Some(9),
            ..Default::default()
        };
        let mut destroyed = 0;
        let ok = source.create_cube_or_release(true, &|_| false, &mut |_| destroyed += 1);
        assert!(!ok);
        assert_eq!(destroyed, 1);
        assert_eq!(source.pixels, None);
    }

    
}
