//! m49: anim get-or-create, face data apply, note record load.
use crate::common::*;

// ---- 00556050: anim object get-or-create ----

/// With a scope guard live: an existing anim object logs and returns.
/// Otherwise create one for the actor (null node), set it, and return
/// it.
pub fn get_or_create_anim(has_anim: bool, trace: &mut Trace) -> bool {
    ev(trace, "scope-guard".into());
    if has_anim {
        ev(trace, "log:anim-exists".into());
        return true;
    }
    ev(trace, "create-anim".into());
    ev(trace, "set-anim".into());
    true
}

// ---- 00554d10: face data apply ----

/// Global clear call with the argument. Without a link object: copy
/// the singleton into this object and return. Data is the custom
/// block or the embedded one; the group is the link's 458 block when
/// the index callee returns 0, else its 3F8 block; the apply call
/// runs with (group, data, argument, 0, 0.0).
pub fn apply_face_data(has_link: bool, has_custom: bool, index_result: u32, trace: &mut Trace) {
    ev(trace, "global-clear".into());
    if !has_link {
        ev(trace, "copy-singleton".into());
        return;
    }
    ev(trace, format!("apply:{}:{}", if index_result == 0 { "458" } else { "3f8" }, has_custom));
}

// ---- 00545660: note record load ----

pub enum NoteChunk {
    EditorId,
    Bounds,
    FullName,
    Model,
    Icon,
    IdY,
    IdZ,
    TypeByte(i8),
    OwnerQuest,
    TextureName,
    Sound,
    Text,
    TextureChunk,
    Other(u32),
}

/// Type must be 0x31. Header load, then chunks: EDID, OBND, FULL,
/// MODL/MODT, ICON dispatch to members. YNAM/ZNAM store raw ids into
/// 64/68. DATA's byte changes the note type. ONAM head-adds nonzero
/// ids to the owner list. XNAM names the note texture when present.
/// The default arm depends on the current type: 0 takes SNAM into 6C;
/// 1 loads TNAM into the description; 2 forwards texture chunks to
/// the note texture; 3 takes SNAM into 70 and TNAM into 6C.
pub fn load_note_record(
    type_ok: bool,
    chunks: &[NoteChunk],
    note_type: &mut i8,
    has_texture: bool,
    has_description: bool,
    trace: &mut Trace,
) -> bool {
    if !type_ok {
        return false;
    }
    ev(trace, "load-header".into());
    for chunk in chunks {
        match chunk {
            NoteChunk::EditorId => ev(trace, "set-editor-id".into()),
            NoteChunk::Bounds => ev(trace, "read-bounds".into()),
            NoteChunk::FullName => ev(trace, "load-full-name".into()),
            NoteChunk::Model => ev(trace, "load-model".into()),
            NoteChunk::Icon => ev(trace, "load-icon".into()),
            NoteChunk::IdY => ev(trace, "store-id:64".into()),
            NoteChunk::IdZ => ev(trace, "store-id:68".into()),
            NoteChunk::TypeByte(new_type) => {
                *note_type = *new_type;
                ev(trace, "change-note-type".into());
            }
            NoteChunk::OwnerQuest => ev(trace, "add-owner-quest".into()),
            NoteChunk::TextureName => {
                if has_texture {
                    ev(trace, "name-texture".into());
                }
            }
            NoteChunk::Sound => match *note_type {
                0 => ev(trace, "store-id:6c".into()),
                3 => ev(trace, "store-id:70".into()),
                _ => {}
            },
            NoteChunk::Text => match *note_type {
                1 => {
                    if has_description {
                        ev(trace, "load-description".into());
                    }
                }
                3 => ev(trace, "store-id:6c".into()),
                _ => {}
            },
            NoteChunk::TextureChunk => {
                if *note_type == 2 && has_texture {
                    ev(trace, "load-note-texture".into());
                }
            }
            NoteChunk::Other(_) => {}
        }
    }
    true
}
