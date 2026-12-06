//! # カリング処理と分割スキンインスタンス
//!
//! カリング処理器のフラスタム設定、平面判定によるオブジェクト処理、
//! ハンドラ付きワーカー処理、処理分岐、分割スキンインスタンスの
//! コピー・複製・生成・ビューア文字列を扱う。外部依存は名前つき
//! シームとして分離し、分岐と走査順序を再現する。

/// 7つの整数値の組（フラスタム元データのコピー単位）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SevenInts {
    /// 値列。
    pub values: [i32; 7],
}

/// カリング処理器。
#[derive(Clone, Debug, Default)]
pub struct CullingProcessor {
    /// フラスタム元データの保持先（対象がある場合のみ有効）。
    pub frustum_source: Option<SevenInts>,
    /// フラスタム設定済みデータ。
    pub frustum: SevenInts,
    /// 対象オブジェクトへの参照オフセット相当（0 は無し）。
    pub target_offset: usize,
    /// 処理フラグ（設定後に 63 になる）。
    pub flags: u32,
    /// 汎用フィールド（ハンドラ処理で一時差し替えされる）。
    pub field_at_8: usize,
}

impl CullingProcessor {
    /// ソースからフラスタムを設定する。
    ///
    /// 対象が存在する場合のみ、7つの整数値をコピーし、フラスタム設定
    /// シームを呼び、フラグに 63 を設定する。
    pub fn set_from_source(
        &mut self,
        source: &SevenInts,
        apply_frustum: &mut dyn FnMut(&SevenInts),
    ) {
        if self.target_offset != 0 {
            self.frustum_source = Some(*source);
            apply_frustum(source);
            self.flags = 63;
        }
    }
}

/// 平面判定の結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaneSide {
    /// 平面の内側（処理継続）。
    Inside,
    /// 平面と交差（その平面を無効化）。
    Intersecting,
    /// 平面の外側（処理中断）。
    Outside,
}

/// オブジェクト平面判定のシーム。
pub trait PlaneTestSeams {
    /// オブジェクトが境界を持つか。
    fn object_has_bound(&self, object: u32) -> bool;
    /// 平面が有効か。
    fn is_plane_active(&self, index: usize) -> bool;
    /// 平面に対するオブジェクトの側を判定する。
    fn plane_side(&mut self, object: u32, index: usize) -> PlaneSide;
    /// 平面を無効化する。
    fn disable_plane(&mut self, index: usize);
    /// 有効平面状態を保存する。
    fn save_plane_state(&self) -> u64;
    /// 有効平面状態を復元する。
    fn restore_plane_state(&mut self, state: u64);
    /// オブジェクトのコールバックを呼ぶ。
    fn invoke_callback(&mut self, object: u32);
}

/// オブジェクトを平面群で判定して処理する。
///
/// 境界を持たない場合は何もしない。有効平面状態を保存し、6平面を
/// 順に判定する。外側なら中断、交差ならその平面を無効化する。
/// 6平面すべてを通過したらコールバックを呼び、最後に状態を復元する。
pub fn cull_object_against_planes(
    processor: &CullingProcessor,
    seams: &mut dyn PlaneTestSeams,
    object: u32,
) {
    let _ = processor;
    if seams.object_has_bound(object) {
        let saved = seams.save_plane_state();
        let mut i = 0usize;
        while i < 6 {
            if seams.is_plane_active(i) {
                match seams.plane_side(object, i) {
                    PlaneSide::Outside => break,
                    PlaneSide::Intersecting => seams.disable_plane(i),
                    PlaneSide::Inside => {}
                }
            }
            i += 1;
        }
        if i == 6 {
            seams.invoke_callback(object);
        }
        seams.restore_plane_state(saved);
    }
}

/// オブジェクト処理の分岐。
///
/// ビット12が立っていれば、ビット20が立っていない場合のみコール
/// バックを呼ぶ。ビット12が無く、ビット11が無く、処理器フラグが
/// 非ゼロなら平面判定処理へ回し、それ以外はコールバックを呼ぶ。
pub fn process_object_dispatch(
    processor: &CullingProcessor,
    seams: &mut dyn PlaneTestSeams,
    object: u32,
    object_flags: u32,
) {
    let bit = |n: u32| object_flags & (1 << n) != 0;
    if bit(12) {
        if !bit(20) {
            seams.invoke_callback(object);
        }
    } else if !bit(11) && processor.flags != 0 {
        cull_object_against_planes(processor, seams, object);
    } else {
        seams.invoke_callback(object);
    }
}

/// ハンドラ付きワーカー処理のシーム。
pub trait WorkerHandlerSeams {
    /// カメラ参照を引く（識別子、0 は無し）。
    fn lookup_camera_ref(&mut self) -> u32;
    /// 参照のスロット35（ワーカー適用）を呼ぶ。
    fn ref_apply_worker(&mut self, reference: u32, worker: usize);
    /// ハンドラ処理を呼ぶ。
    fn run_handler(&mut self);
    /// カメラからフラスタムを設定する。
    fn set_from_camera(&mut self, worker: usize);
    /// 参照のスロット36を呼ぶ。
    fn ref_finish(&mut self, reference: u32);
    /// 参照カウントを減らし、新しい値を返す。
    fn decrement_ref(&mut self, reference: u32) -> i32;
    /// 参照の破棄スロットを呼ぶ。
    fn ref_destroy(&mut self, reference: u32);
}

/// ハンドラ付きでワーカーを処理する。
///
/// ワーカーとハンドラが両方ある場合のみ処理する。対象を設定して
/// フラスタム元を取り込み、一時差し替えがあれば汎用フィールドを
/// 差し替え、参照が引けた場合は適用と後処理を行い、最後に差し替えを
/// 戻し、対象を消し、参照カウントを減らして 0 なら破棄する。
#[allow(clippy::too_many_arguments)]
pub fn process_worker_with_handler(
    processor: &mut CullingProcessor,
    seams: &mut dyn WorkerHandlerSeams,
    worker: Option<usize>,
    has_handler: bool,
    temporary: Option<usize>,
    frustum_source: &SevenInts,
    apply_frustum: &mut dyn FnMut(&SevenInts),
) {
    if let (Some(worker), true) = (worker, has_handler) {
        processor.target_offset = worker;
        processor.set_from_source(frustum_source, apply_frustum);
        let mut previous = 0usize;
        if let Some(temp) = temporary {
            previous = processor.field_at_8;
            processor.field_at_8 = temp;
        }
        let mut reference = 0u32;
        if processor.field_at_8 == 0 {
            reference = seams.lookup_camera_ref();
            if reference != 0 {
                seams.ref_apply_worker(reference, worker);
            }
        }
        seams.run_handler();
        if reference != 0 {
            seams.set_from_camera(worker);
            seams.ref_finish(reference);
        }
        if temporary.is_some() {
            processor.field_at_8 = previous;
        }
        processor.target_offset = 0;
        if reference != 0 && seams.decrement_ref(reference) == 0 {
            seams.ref_destroy(reference);
        }
    }
}

/// 分割スキンの部位エントリ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BodyPartEntry {
    /// バイト1。
    pub byte1: u8,
    /// バイト2。
    pub byte2: u8,
    /// 部位識別子（末尾の16ビット値）。
    pub part_id: u16,
    /// 有効フラグ。
    pub enabled: bool,
    /// 状態変化フラグ。
    pub start_net_bone_set: bool,
}

/// 分割スキンインスタンス。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DismemberSkinInstance {
    /// 部位エントリ列。
    pub entries: Vec<BodyPartEntry>,
    /// 状態フラグ。
    pub state_flag: bool,
    /// ルート親（識別子）。
    pub root_parent: u32,
    /// 骨列（識別子列）。
    pub bones: Vec<u32>,
    /// 骨総数（スキンデータ由来）。
    pub bone_count: usize,
}

impl DismemberSkinInstance {
    /// コピーする。基底コピーシームの後、エントリ件数に応じて列を
    /// 複製し（0件なら空にし）、状態フラグをコピーする。
    pub fn copy_dismember_data(
        &self,
        dest: &mut DismemberSkinInstance,
        base_copy: &mut dyn FnMut(&DismemberSkinInstance, &mut DismemberSkinInstance),
    ) {
        base_copy(self, dest);
        if !self.entries.is_empty() {
            dest.entries = self.entries.clone();
        } else {
            dest.entries = Vec::new();
        }
        dest.state_flag = self.state_flag;
    }

    /// 複製する。新しいインスタンスを生成してコピー処理を行い、
    /// ルート親と各骨を複製マップシームで解決（引けなければ元の値）
    /// して返す。
    pub fn clone_dismember(
        &self,
        clone_map: &dyn Fn(u32) -> Option<u32>,
    ) -> DismemberSkinInstance {
        let mut dest = DismemberSkinInstance::default();
        let mut noop = |_: &DismemberSkinInstance, _: &mut DismemberSkinInstance| {};
        self.copy_dismember_data(&mut dest, &mut noop);
        dest.root_parent = clone_map(self.root_parent).unwrap_or(self.root_parent);
        dest.bones = (0..self.bone_count)
            .map(|i| {
                let original = self.bones.get(i).copied().unwrap_or(0);
                clone_map(original).unwrap_or(original)
            })
            .collect();
        dest.bone_count = self.bone_count;
        dest
    }

    /// ビューア文字列を生成する。基底文字列の後、種別名、部位数、
    /// 状態フラグを加え、各エントリを書式化して加える。
    pub fn collect_viewer_strings(
        &self,
        out: &mut Vec<String>,
        base_strings: &mut dyn FnMut(&mut Vec<String>),
        type_name: &str,
    ) {
        base_strings(out);
        out.push(type_name.to_string());
        out.push(format!("Num Partitions: {}", self.entries.len()));
        out.push(format!("Visible: {}", self.state_flag));
        for (i, entry) in self.entries.iter().enumerate() {
            let mut text = format!(
                "{i} = BodyPart {} [{}",
                entry.part_id,
                if entry.enabled { "Enabled" } else { "Disabled" }
            );
            if entry.start_net_bone_set {
                text.push_str(", State Change");
            }
            text.push(']');
            out.push(text);
        }
    }
}

/// 分割スキンインスタンスを生成する（確保シーム経由）。
///
/// 0x40 バイトの確保に成功すれば、初期化済みインスタンスを返す。
/// 失敗した場合は無しを返す。
pub fn create_dismember_skin_instance(
    allocate: &mut dyn FnMut(usize) -> bool,
) -> Option<DismemberSkinInstance> {
    if allocate(0x40) {
        Some(DismemberSkinInstance::default())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_from_source_only_with_target() {
        let mut p = CullingProcessor::default();
        let mut applied = false;
        let src = SevenInts { values: [1, 2, 3, 4, 5, 6, 7] };
        p.set_from_source(&src, &mut |_| applied = true);
        assert!(!applied);
        p.target_offset = 8;
        p.set_from_source(&src, &mut |_| applied = true);
        assert!(applied);
        assert_eq!(p.flags, 63);
        assert_eq!(p.frustum_source, Some(src));
    }

    #[test]
    fn dismember_copy_and_clone() {
        let src = DismemberSkinInstance {
            entries: vec![BodyPartEntry { byte1: 1, byte2: 2, part_id: 9, enabled: true, start_net_bone_set: false }],
            state_flag: true,
            root_parent: 10,
            bones: vec![20, 30],
            bone_count: 2,
        };
        let clone = src.clone_dismember(&|h| if h == 20 { Some(200) } else { None });
        assert_eq!(clone.entries.len(), 1);
        assert!(clone.state_flag);
        assert_eq!(clone.root_parent, 10);
        assert_eq!(clone.bones, vec![200, 30]);
    }

    #[test]
    fn dismember_viewer_strings_format() {
        let inst = DismemberSkinInstance {
            entries: vec![BodyPartEntry { part_id: 3, enabled: false, start_net_bone_set: true, ..Default::default() }],
            state_flag: false,
            ..Default::default()
        };
        let mut out = Vec::new();
        let mut noop = |_: &mut Vec<String>| {};
        inst.collect_viewer_strings(&mut out, &mut noop, "DismemberSkin");
        assert_eq!(out[3], "0 = BodyPart 3 [Disabled, State Change]");
    }

    #[test]
    fn create_instance_allocation_gate() {
        assert!(create_dismember_skin_instance(&mut |_| true).is_some());
        assert!(create_dismember_skin_instance(&mut |_| false).is_none());
    }
}
