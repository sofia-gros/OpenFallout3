//! Record loaders and the image-space modifier copy
//! (addresses in MAPPING.md).

/// One scripted file step for the loader drafts: chunk tags are fed
/// in order, 0 ends the loop; `advance_ok` is the per-iteration
/// trailer result.
pub struct LoaderScript {
    pub form_type: u8,
    pub chunks: Vec<u32>,
    pub advance: Vec<bool>,
    pub chunk_size: u32,
    pub warnings: i32,
}

/// 0x004c2d70: climate record load. Rejects form types other than
/// 0x36 before any other call; then base load + flag clear; per
/// chunk: EDID reads chunk_size bytes capped at a 512 read and sets
/// the editor id, OBND goes to the bounds seam, WLST wraps the
/// weather-list seam in the warning state and logs when the warning
/// count grew, FNAM..FNAP (0x4d414e46..=0x4d414e50) load a sun
/// texture only for offsets < 2, MODL loads the model, FNAM-T
/// (0x4d414e54) reads 6 time bytes. A failed trailer breaks the loop.
pub fn load_climate_record(script: &LoaderScript) -> (bool, Vec<String>) {
    if script.form_type != 0x36 { return (false, Vec::new()); }
    let mut ev = vec!["base-load".to_string(), "clear-flag".to_string()];
    let mut warnings = script.warnings;
    for (idx, &chunk) in script.chunks.iter().enumerate() {
        if chunk == 0 { break; }
        match chunk {
            0x44494445 => ev.push(format!("editor-id:{}", script.chunk_size)),
            0x444e424f => ev.push("bounds".into()),
            0x54534c57 => {
                let before = warnings;
                ev.push("warn-on".into());
                ev.push("weather-list".into());
                ev.push("warn-off".into());
                warnings += 1; // scripted: the seam raised one warning
                if warnings > before { ev.push("log-name".into()); }
            }
            0x4d414e46..=0x4d414e50 => {
                let off = chunk - 0x4d414e46;
                if off < 2 { ev.push(format!("sun-texture:{}", off)); }
            }
            0x4c444f4d => ev.push("model".into()),
            0x4d414e54 => ev.push("time-bytes:6".into()),
            _ => {}
        }
        if !script.advance.get(idx).copied().unwrap_or(true) { break; }
    }
    (true, ev)
}

/// 0x004c33b0: spell record load. Rejects types other than 0x53;
/// EDID/OBND as in the climate loader; DNAM reads the whole data
/// block into a temporary: when the file size is below the block
/// size it copies 0x38 bytes, sets first[14] = 1.0, then copies
/// 0x5c bytes from temp.first[14] into second; otherwise it copies
/// the whole block; the endian seam runs afterwards when set.
/// Returns (accepted, events, first14 marker after the DNAM step).
pub fn load_spell_record(form_type: u8, chunks: &[u32], advance: &[bool], file_size: usize, endian: bool) -> (bool, Vec<String>, Option<f32>) {
    if form_type != 0x53 { return (false, Vec::new(), None); }
    let mut ev = vec!["base-load".to_string(), "clear-flag".to_string()];
    let mut marker = None;
    for (idx, &chunk) in chunks.iter().enumerate() {
        if chunk == 0 { break; }
        match chunk {
            0x44494445 => ev.push("editor-id".into()),
            0x444e424f => ev.push("bounds".into()),
            0x4d414e44 => {
                if file_size < 152 {
                    ev.push("copy:56".into());
                    marker = Some(1.0f32);
                    ev.push("set-first14:1".into());
                    ev.push("copy-second:92".into());
                } else {
                    ev.push("copy:152".into());
                }
                if endian { ev.push("endian-swap".into()); }
            }
            _ => {}
        }
        if !advance.get(idx).copied().unwrap_or(true) { break; }
    }
    (true, ev, marker)
}

/// 0x004c6ec0: image-space modifier copy. A failed cast does
/// nothing. On success: snapshot the source (the 0x004c3920 body),
/// base-copy, virtual refresh, copy the header block, then for each
/// of the 14 named key arrays in body order — allocate, copy, and
/// rebuild its curve (colour arrays use the colour rebuild, scalar
/// arrays the scalar rebuild) — then the 21x2 pair arrays the same
/// way. Returns the ordered event trace.
pub fn copy_image_space_modifier(cast_ok: bool, counts: &[u32; 14], pair_counts: &[[u32; 2]; 21]) -> Vec<String> {
    if !cast_ok { return Vec::new(); }
    let mut ev = vec!["snapshot".to_string(), "base-copy".to_string(), "refresh".to_string(), "copy-header".to_string()];
    // body order of (count field, curve kind): scalar, scalar,
    // colour, colour, then ten scalar.
    let kinds = ['s', 's', 'c', 'c', 's', 's', 's', 's', 's', 's', 's', 's', 's', 's'];
    for (i, &n) in counts.iter().enumerate() {
        ev.push(format!("alloc:{}:{}", i, n));
        ev.push(format!("copy:{}", i));
        ev.push(format!("rebuild:{}:{}", if kinds[i] == 'c' { "colour" } else { "scalar" }, i));
    }
    for i in 0..21 {
        for j in 0..2 {
            ev.push(format!("alloc-pair:{}:{}:{}", i, j, pair_counts[i][j]));
            ev.push(format!("copy-pair:{}:{}", i, j));
            ev.push(format!("rebuild-pair:{}:{}", i, j));
        }
    }
    ev
}
