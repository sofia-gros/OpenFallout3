//! 状態コピー・コンストラクタ・セル判定 (原典アドレスは証拠コメントに記載)。

/// 0x006117e0: ツリー LOD タスクのコンストラクタ。
#[derive(Debug, PartialEq)]
pub struct LodTask { pub priority: i32, pub block: usize, pub loaded: bool, pub cell_x: i32, pub cell_y: i32, pub lod: i32, pub header_parsed: bool, pub task_name: String, pub task_flag: i32, pub fade_queued: bool }
pub fn lod_task_new_006117e0(block: usize, editor_name: &str, cell_x: i32, cell_y: i32, lod: i32, format_path: &mut dyn FnMut(&str, &str, i32, i16, i16) -> String) -> LodTask {
    // 基底コンストラクタへ渡す優先度は 3。セル座標は原典で short へ切り詰める。
    let path = format_path(editor_name, editor_name, lod, cell_x as i16, cell_y as i16);
    LodTask { priority: 3, block, loaded: false, cell_x, cell_y, lod, header_parsed: false, task_name: path[5..].to_string(), task_flag: 0, fade_queued: false }
}

