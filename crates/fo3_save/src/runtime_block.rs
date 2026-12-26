//! エンジンランタイム状態の `.fos` ネイティブ格納ブロック (グローバルデータ タイプ 1001)。
//!
//! サイドカーファイル (`.runtime.bin` / `.containers.bin`) への逃避を廃止し、
//! `.fos` の `global_data_1000` 表に正規エントリとして直接書き込む。
//! `SaveFile::read` / `SaveFile::write` のディレクトリ整合・末尾余り検査の対象になる。

use std::collections::{HashMap, HashSet};

use fo3_esm::FormId;
use fo3_script::ScriptVm;

use crate::error::{Result, SaveError};

/// `SaveFile::global_data_1000` に格納するエンジンランタイム状態のタイプ ID。
pub const GLOBAL_DATA_TYPE_ENGINE_RUNTIME: u32 = 1001;

const MAGIC: &[u8; 8] = b"FO3RT02\0";
const MAX_COUNT: usize = 65_536;
const MAX_STR_LEN: usize = 65_536;

/// `.fos` に直接保存されるランタイム状態スナップショット。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EngineRuntimeState {
    pub disabled_objects: Vec<u32>,
    pub dead_refs: Vec<u32>,
    pub said_once_infos: Vec<u32>,
    pub inventory: Vec<(u32, u32)>,
    pub equipped_items: Vec<(u32, Vec<u32>)>,
    pub globals: Vec<(String, f32)>,
    pub player_controls_enabled: bool,
    pub container_inventories: Vec<(u32, Vec<(u32, u32, String)>)>,
}

impl EngineRuntimeState {
    /// `ScriptVm` のランタイム状態を決定的順序 (ソート済み) でキャプチャする。
    pub fn capture(vm: &ScriptVm) -> Self {
        let mut disabled_objects: Vec<u32> = vm.disabled_objects.iter().map(|f| f.0).collect();
        disabled_objects.sort_unstable();

        let mut dead_refs: Vec<u32> = vm.world_state.dead_refs.iter().map(|f| f.0).collect();
        dead_refs.sort_unstable();

        let mut said_once_infos: Vec<u32> =
            vm.world_state.said_once_infos.iter().map(|f| f.0).collect();
        said_once_infos.sort_unstable();

        let mut inventory: Vec<(u32, u32)> = vm.inventory.iter().map(|(f, c)| (f.0, *c)).collect();
        inventory.sort_unstable();

        let mut equipped_items: Vec<(u32, Vec<u32>)> = vm
            .equipped_items
            .iter()
            .map(|(actor, items)| {
                let mut ids: Vec<u32> = items.iter().map(|f| f.0).collect();
                ids.sort_unstable();
                (actor.0, ids)
            })
            .collect();
        equipped_items.sort_by_key(|(actor, _)| *actor);

        let mut globals: Vec<(String, f32)> =
            vm.globals.iter().map(|(k, v)| (k.clone(), *v)).collect();
        globals.sort_by(|a, b| a.0.cmp(&b.0));

        let mut container_inventories: Vec<(u32, Vec<(u32, u32, String)>)> = vm
            .container_inventories
            .iter()
            .map(|(refr, stacks)| {
                let items = stacks
                    .iter()
                    .map(|(fid, cnt, name)| (fid.0, *cnt, name.clone()))
                    .collect();
                (*refr, items)
            })
            .collect();
        container_inventories.sort_by_key(|(refr, _)| *refr);

        Self {
            disabled_objects,
            dead_refs,
            said_once_infos,
            inventory,
            equipped_items,
            globals,
            player_controls_enabled: vm.player_controls_enabled,
            container_inventories,
        }
    }

    /// 保持状態を `ScriptVm` へ書き戻す。
    pub fn apply(&self, vm: &mut ScriptVm) {
        vm.disabled_objects = self.disabled_objects.iter().copied().map(FormId).collect();
        vm.world_state.dead_refs = self.dead_refs.iter().copied().map(FormId).collect();
        vm.world_state.said_once_infos =
            self.said_once_infos.iter().copied().map(FormId).collect();
        vm.inventory = self.inventory.iter().map(|&(id, c)| (FormId(id), c)).collect();
        vm.equipped_items = self
            .equipped_items
            .iter()
            .map(|(actor, items)| {
                let set: HashSet<FormId> = items.iter().copied().map(FormId).collect();
                (FormId(*actor), set)
            })
            .collect();
        for (k, v) in &self.globals {
            vm.globals.insert(k.clone(), *v);
        }
        vm.player_controls_enabled = self.player_controls_enabled;
        let mut restored: HashMap<u32, Vec<(FormId, u32, String)>> =
            HashMap::with_capacity(self.container_inventories.len());
        for (refr, stacks) in &self.container_inventories {
            let items = stacks
                .iter()
                .map(|(id, cnt, name)| (FormId(*id), *cnt, name.clone()))
                .collect();
            restored.insert(*refr, items);
        }
        vm.container_inventories = restored;
    }

    /// バイナリ表現へ符号化する。
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(MAGIC);
        write_u32_list(&mut out, &self.disabled_objects);
        write_u32_list(&mut out, &self.dead_refs);
        write_u32_list(&mut out, &self.said_once_infos);

        out.extend_from_slice(&(self.inventory.len() as u32).to_le_bytes());
        for &(id, cnt) in &self.inventory {
            out.extend_from_slice(&id.to_le_bytes());
            out.extend_from_slice(&cnt.to_le_bytes());
        }

        out.extend_from_slice(&(self.equipped_items.len() as u32).to_le_bytes());
        for (actor, items) in &self.equipped_items {
            out.extend_from_slice(&actor.to_le_bytes());
            write_u32_list(&mut out, items);
        }

        out.extend_from_slice(&(self.globals.len() as u32).to_le_bytes());
        for (k, v) in &self.globals {
            write_str(&mut out, k);
            out.extend_from_slice(&v.to_le_bytes());
        }

        out.push(if self.player_controls_enabled { 1 } else { 0 });

        out.extend_from_slice(&(self.container_inventories.len() as u32).to_le_bytes());
        for (refr, stacks) in &self.container_inventories {
            out.extend_from_slice(&refr.to_le_bytes());
            out.extend_from_slice(&(stacks.len() as u32).to_le_bytes());
            for (id, cnt, name) in stacks {
                out.extend_from_slice(&id.to_le_bytes());
                out.extend_from_slice(&cnt.to_le_bytes());
                write_str(&mut out, name);
            }
        }
        out
    }

    /// バイナリ表現から復号する (境界・余りバイトを厳密検査)。
    pub fn decode(data: &[u8]) -> Result<Self> {
        if data.len() < MAGIC.len() || &data[..MAGIC.len()] != MAGIC {
            return Err(SaveError::InvalidBlock(
                "invalid engine runtime block magic".to_string(),
            ));
        }
        let mut cur = Reader { data, pos: MAGIC.len() };
        let disabled_objects = cur.read_u32_list("disabled_objects")?;
        let dead_refs = cur.read_u32_list("dead_refs")?;
        let said_once_infos = cur.read_u32_list("said_once_infos")?;

        let n_inv = cur.read_count("inventory")?;
        let mut inventory = Vec::with_capacity(n_inv);
        for _ in 0..n_inv {
            inventory.push((cur.read_u32()?, cur.read_u32()?));
        }

        let n_eq = cur.read_count("equipped_items")?;
        let mut equipped_items = Vec::with_capacity(n_eq);
        for _ in 0..n_eq {
            let actor = cur.read_u32()?;
            let items = cur.read_u32_list("equipped_actor_items")?;
            equipped_items.push((actor, items));
        }

        let n_glob = cur.read_count("globals")?;
        let mut globals = Vec::with_capacity(n_glob);
        for _ in 0..n_glob {
            let key = cur.read_str()?;
            let val = f32::from_bits(cur.read_u32()?);
            globals.push((key, val));
        }

        let player_controls_enabled = cur.read_u8()? != 0;

        let n_cont = cur.read_count("container_inventories")?;
        let mut container_inventories = Vec::with_capacity(n_cont);
        for _ in 0..n_cont {
            let refr = cur.read_u32()?;
            let n_stacks = cur.read_count("container_stacks")?;
            let mut stacks = Vec::with_capacity(n_stacks);
            for _ in 0..n_stacks {
                let id = cur.read_u32()?;
                let cnt = cur.read_u32()?;
                let name = cur.read_str()?;
                stacks.push((id, cnt, name));
            }
            container_inventories.push((refr, stacks));
        }

        if cur.pos != data.len() {
            return Err(SaveError::InvalidBlock(format!(
                "trailing bytes in engine runtime block: {}",
                data.len() - cur.pos
            )));
        }

        Ok(Self {
            disabled_objects,
            dead_refs,
            said_once_infos,
            inventory,
            equipped_items,
            globals,
            player_controls_enabled,
            container_inventories,
        })
    }
}

fn write_u32_list(out: &mut Vec<u8>, items: &[u32]) {
    out.extend_from_slice(&(items.len() as u32).to_le_bytes());
    for &v in items {
        out.extend_from_slice(&v.to_le_bytes());
    }
}

fn write_str(out: &mut Vec<u8>, s: &str) {
    let b = s.as_bytes();
    out.extend_from_slice(&(b.len() as u32).to_le_bytes());
    out.extend_from_slice(b);
}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn read_u8(&mut self) -> Result<u8> {
        let b = *self
            .data
            .get(self.pos)
            .ok_or_else(|| SaveError::InvalidBlock("truncated runtime block u8".to_string()))?;
        self.pos += 1;
        Ok(b)
    }

    fn read_u32(&mut self) -> Result<u32> {
        let s = self
            .data
            .get(self.pos..self.pos + 4)
            .ok_or_else(|| SaveError::InvalidBlock("truncated runtime block u32".to_string()))?;
        self.pos += 4;
        Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }

    fn read_count(&mut self, field: &str) -> Result<usize> {
        let n = self.read_u32()? as usize;
        if n > MAX_COUNT {
            return Err(SaveError::InvalidBlock(format!(
                "runtime block {field} count out of range: {n}"
            )));
        }
        Ok(n)
    }

    fn read_u32_list(&mut self, field: &str) -> Result<Vec<u32>> {
        let n = self.read_count(field)?;
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            out.push(self.read_u32()?);
        }
        Ok(out)
    }

    fn read_str(&mut self) -> Result<String> {
        let len = self.read_u32()? as usize;
        if len > MAX_STR_LEN {
            return Err(SaveError::InvalidBlock(format!(
                "runtime block string len out of range: {len}"
            )));
        }
        let s = self
            .data
            .get(self.pos..self.pos + len)
            .ok_or_else(|| SaveError::InvalidBlock("truncated runtime block string".to_string()))?;
        self.pos += len;
        Ok(String::from_utf8_lossy(s).into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EngineSaveState, SaveFile, SaveMeta};

    #[test]
    fn runtime_state_round_trips_natively_in_fos() {
        let mut vm = ScriptVm::new();
        vm.disabled_objects.insert(FormId(0x0003_00F1));
        vm.world_state.dead_refs.insert(FormId(0x0005_442F));
        vm.world_state.said_once_infos.insert(FormId(0x0003_0A19));
        vm.inventory.insert(FormId(0x0000_431E), 2);
        vm.equipped_items
            .entry(FormId(0x0000_0014))
            .or_default()
            .insert(FormId(0x0000_431E));
        vm.globals.insert("gamehour".to_string(), 14.5);
        vm.player_controls_enabled = false;
        vm.container_inventories.insert(
            0x0003_0010,
            vec![(FormId(0x0000_434F), 10, "10mm Round".to_string())],
        );

        let snap = EngineSaveState::capture(&vm, SaveMeta::default());
        let file = snap.to_save_file();
        assert_eq!(file.global_data_1000.len(), 1);
        assert_eq!(
            file.global_data_1000[0].type_id,
            GLOBAL_DATA_TYPE_ENGINE_RUNTIME
        );

        let bytes = file.write();
        let read_back = SaveFile::read(&bytes, &|v| Some(v)).expect("SaveFile::read");
        let restored = EngineSaveState::from_save_file(&read_back);
        let mut fresh_vm = ScriptVm::new();
        restored.apply(&mut fresh_vm);

        assert!(fresh_vm.disabled_objects.contains(&FormId(0x0003_00F1)));
        assert!(fresh_vm.world_state.dead_refs.contains(&FormId(0x0005_442F)));
        assert!(fresh_vm
            .world_state
            .said_once_infos
            .contains(&FormId(0x0003_0A19)));
        assert_eq!(fresh_vm.inventory.get(&FormId(0x0000_431E)), Some(&2));
        assert!(fresh_vm
            .equipped_items
            .get(&FormId(0x0000_0014))
            .is_some_and(|s| s.contains(&FormId(0x0000_431E))));
        assert_eq!(fresh_vm.globals.get("gamehour"), Some(&14.5));
        assert!(!fresh_vm.player_controls_enabled);
        assert_eq!(
            fresh_vm.container_inventories.get(&0x0003_0010),
            Some(&vec![(FormId(0x0000_434F), 10, "10mm Round".to_string())])
        );
    }
}
