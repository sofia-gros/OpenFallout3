//! バックグラウンド・ストリーミングローダー (Phase 12-H)。
//!
//! 原典 Fallout 3 は `ExteriorCellLoaderTask` をバックグラウンドタスクとして
//! 実行し、屋外セルのロードでフレームを止めない (出荷 INI の
//! [BackgroundLoad] bBackgroundCellLoads=1 が既定)。本モジュールは同じ
//! 構造を採る: 専用ワーカースレッドがセル群ロードの「準備」フェーズ
//! (`loader::prepare_cell_targets`: セル探索・REFR 解決・NIF パース・
//! シーン構築・テクスチャの GPU アップロード) を実行し、メインスレッドは
//! 毎フレーム非ブロッキングに結果を取り込んで、物理構築とマージだけを
//! 行う。レンダリングがワーカーを待つことはない。
//!
//! ワーカーは自前の VFS / NIF キャッシュ / テクスチャキャッシュを持つ
//! (資源の二重保持は生じるが、内容と可視結果は同一。原典のバックグラウンド
//! ローダーもメイン側とキャッシュを共有しない)。wgpu の Device / Queue /
//! RenderContext は Send + Sync のためメインスレッドと共有する。

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

use fo3_esm::EsmMasterContext;
use fo3_render::{GpuTexture, NifCache, RenderContext};

use crate::loader::{prepare_cell_targets, LoadedSceneResult};
use crate::types::ViewerTarget;

/// ワーカーへのジョブ (1 グリッド分)。
struct StreamJob {
    world_edid: String,
    grid: (i32, i32),
}

/// ワーカーからの完了通知。
pub struct StreamDone {
    pub world_edid: String,
    pub grid: (i32, i32),
    pub result: LoadedSceneResult,
}

/// バックグラウンドストリーミングローダーのメインスレッド側ハンドル。
pub struct StreamLoader {
    job_tx: Sender<StreamJob>,
    done_rx: Receiver<StreamDone>,
    /// 要求済みで未完了のグリッド。
    pending: HashSet<(i32, i32)>,
    /// 現在も必要とされているグリッド (不要になったグリッドの結果は破棄)。
    wanted: HashSet<(i32, i32)>,
    _handle: std::thread::JoinHandle<()>,
}

impl StreamLoader {
    /// ワーカースレッドを起動する。VFS 初期化もワーカー側で行うため、
    /// 起動自体はフレームを止めない。
    pub fn spawn(
        device: wgpu::Device,
        queue: wgpu::Queue,
        context: Arc<RenderContext>,
        data_dir: String,
        master_context: Arc<EsmMasterContext>,
    ) -> Self {
        let (job_tx, job_rx) = channel::<StreamJob>();
        let (done_tx, done_rx) = channel::<StreamDone>();
        let handle = std::thread::spawn(move || {
            let mut vfs = crate::init::initialize_vfs(&data_dir);
            let mut nif_cache = NifCache::new();
            let mut texture_cache: HashMap<String, GpuTexture> = HashMap::new();
            while let Ok(job) = job_rx.recv() {
                let target = ViewerTarget::WorldGrids(job.world_edid.clone(), vec![job.grid]);
                let prepared = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    prepare_cell_targets(
                        &device,
                        &queue,
                        &context,
                        &data_dir,
                        &target,
                        &mut vfs,
                        &master_context,
                        &mut nif_cache,
                        &mut texture_cache,
                    )
                }));
                let result = match prepared {
                    Ok(r) => r,
                    Err(_) => {
                        // 従来の同期ロードではアプリごと落ちた箇所。ここでは
                        // 空グリッドとして処理させ、ゲームを継続する。
                        eprintln!(
                            "[StreamLoader] 準備フェーズでパニック (world={}, grid={:?}) — 空結果で継続",
                            job.world_edid, job.grid
                        );
                        let empty = ViewerTarget::WorldGrids(job.world_edid.clone(), vec![]);
                        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            prepare_cell_targets(
                                &device,
                                &queue,
                                &context,
                                &data_dir,
                                &empty,
                                &mut vfs,
                                &master_context,
                                &mut nif_cache,
                                &mut texture_cache,
                            )
                        })) {
                            Ok(r) => r,
                            Err(_) => continue,
                        }
                    }
                };
                if done_tx
                    .send(StreamDone {
                        world_edid: job.world_edid,
                        grid: job.grid,
                        result,
                    })
                    .is_err()
                {
                    break;
                }
            }
        });
        Self {
            job_tx,
            done_rx,
            pending: HashSet::new(),
            wanted: HashSet::new(),
            _handle: handle,
        }
    }

    /// グリッドのロードを要求する。既に要求済みなら wanted の再表明のみ。
    pub fn request(&mut self, world_edid: &str, grid: (i32, i32)) {
        self.wanted.insert(grid);
        if self.pending.insert(grid) {
            let _ = self.job_tx.send(StreamJob {
                world_edid: world_edid.to_string(),
                grid,
            });
        }
    }

    /// セル遷移時などに保留状態を全て破棄する。在飛行の結果は
    /// wanted 集合とワールド照合によって破棄される。
    pub fn reset(&mut self) {
        self.pending.clear();
        self.wanted.clear();
    }

    /// 完了済み結果を非ブロッキングに取り出す。不要になったグリッドの
    /// 結果はここで破棄する (何も登録されていないため破棄は無害)。
    pub fn poll(&mut self) -> Vec<StreamDone> {
        let mut out = Vec::new();
        while let Ok(done) = self.done_rx.try_recv() {
            self.pending.remove(&done.grid);
            if self.wanted.contains(&done.grid) {
                out.push(done);
            }
        }
        out
    }

    /// ロード要求中 (未完了) のグリッド数。
    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }
}
