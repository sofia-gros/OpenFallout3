// m03: generate_grass (0x004fcbb0), refresh_actor (0x004ed800)
// Trace-faithful drafts; unidentified callees/globals/tables are named seams.

#[derive(Clone, PartialEq, Debug)]
pub enum Ev3 {
    Populate(u16),
    // refresh_actor
    ExtraConsume,
    FreeExtra,
    PlayerReset,
    MenuEvent,
    ScriptRun,
    SoundA,
    SoundB,
    FlagSet(bool),
    RemoveFound,
    SoundPlay(i32),
    QueueSeqA,
    SeqRefreshA,
    QueueSeqB,
    SeqRefreshB,
    ActorEvent0,
    NodeEvent,
    ProcFlag,
}

// ================= generate_grass =================

pub struct GrassCtx {
    pub heap_type: i32,
    pub can_place: bool,
    pub land_ready: bool,
    pub raw_shift: i32,
    pub divisor_g: i32,
    pub unk08: f32,
    pub flag_1c: bool,
    pub flag_1e: bool,
    pub grid: [[f32; 3]; 3],
    pub origin: (f32, f32, f32),
    pub mode: i32,
    pub height0: f32,
    pub range: u16,
    pub max_angle: u8,
    pub min_angle: u8,
    pub sin_table: Vec<f32>,
    pub pi_const: f32,
    pub rand_const: f64,
    pub rand_queue: Vec<u32>,
    pub rand_idx: usize,
    pub dice_queue: Vec<i32>,
    pub dice_idx: usize,
    pub land_hits: Vec<bool>,
    pub land_idx: usize,
    pub heights: Vec<f32>,
    pub height_idx: usize,
    pub dir_land: (f32, f32, f32),
    pub nrm_land: (f32, f32, f32),
    pub dir_world: (f32, f32, f32),
    pub nrm_world: (f32, f32, f32),
    pub col_land: (f32, f32, f32, f32),
    pub col_world: (f32, f32, f32, f32),
    pub stored: Vec<((f32, f32, f32), f32)>,
    pub log: Vec<Ev3>,
}

fn g_sin(c: &GrassCtx, rad: f32) -> f32 {
    let idx = ((rad as f64 * (512.0 / c.pi_const as f64)) as i32) & 0x1ff;
    c.sin_table[idx as usize]
}

fn g_rand(c: &mut GrassCtx) -> f32 {
    let v = c.rand_queue.get(c.rand_idx).copied().unwrap_or(0);
    c.rand_idx += 1;
    ((v as f32) as f64 * c.rand_const - 1.0) as f32
}

fn g_floor(v: f32) -> f32 {
    let f = v as i32 as f32;
    if v - f >= 0.0 {
        f
    } else {
        f - 1.0
    }
}

fn g_sample(grid: &[[f32; 3]; 3], y_in: f32, x_in: f32) -> f32 {
    let ix = x_in as i32;
    let iy = y_in as i32;
    let mut x = x_in - ix as f32;
    let mut y = y_in - iy as f32;
    let (ixu, iyu) = (ix as usize, iy as usize);
    let (mut v1, mut v2, mut v3) = (0.0f32, 0.0f32, 0.0f32);
    let v0 = grid[iyu][ixu];
    if x > 0.01 {
        v1 = if ix < 2 { grid[iyu][ixu + 1] } else { grid[iyu][ixu] };
        if y > 0.01 {
            if iy < 2 {
                v2 = if ix < 2 { grid[iyu + 1][ixu + 1] } else { grid[iyu + 1][ixu] };
            } else {
                v2 = if ix < 2 { grid[iyu][ixu + 1] } else { grid[iyu][ixu] };
            }
        }
    }
    if y > 0.01 {
        v3 = if iy < 2 { grid[iyu + 1][ixu] } else { grid[iyu][ixu] };
    }
    x = x_in - ix as f32;
    y = y_in - iy as f32;
    (v0 * (1.0 - x) + v1 * x) * (1.0 - y) + (v3 * (1.0 - x) + v2 * x) * y
}

fn normalize(p: (f32, f32, f32)) -> (f32, f32, f32) {
    let len = (p.0 * p.0 + p.1 * p.1 + p.2 * p.2).sqrt();
    if len > 1.0e-6 {
        let s = 1.0 / len;
        (p.0 * s, p.1 * s, p.2 * s)
    } else {
        (0.0, 0.0, 0.0)
    }
}

pub fn generate_grass(c: &mut GrassCtx) {
    let old_heap = c.heap_type;
    c.heap_type = 0x1c;
    let max_z = g_sin(c, (c.max_angle as f64 * 0.01745329238474369) as f32);
    let min_z = g_sin(c, (c.min_angle as f64 * 0.01745329238474369) as f32);
    if c.can_place && c.land_ready {
        let raw_size = c.raw_shift << 8;
        let cell_size = raw_size as f32;
        let mut n = (cell_size / c.unk08) as u16;
        let max_n = (raw_size / c.divisor_g) as u16;
        if n > max_n {
            n = max_n;
        }
        let mut count: u16 = 0;
        let nf = n as f32;
        for i in 0..n as i32 {
            for j in 0..n as i32 {
                let mut pos = (
                    c.origin.0 + (i as f32) * (cell_size / nf),
                    c.origin.1 + (j as f32) * (cell_size / nf),
                    c.origin.2,
                );
                let density = g_sample(&c.grid, (j as f32) * (3.0 / nf), (i as f32) * (3.0 / nf));
                let threshold = (density * 32768.0) as u32;
                if threshold == 0 {
                    continue;
                }
                let dice = c.dice_queue.get(c.dice_idx).copied().unwrap_or(0);
                c.dice_idx += 1;
                if (dice as u32) >= threshold {
                    continue;
                }
                let mut height = 0.0f32;
                let r1 = g_rand(c);
                pos.0 += r1 * c.unk08;
                let r2 = g_rand(c);
                pos.1 += c.unk08 * r2;
                pos.0 = g_floor(pos.0);
                pos.1 = g_floor(pos.1);
                pos.2 = 0.0;
                let on_land = c.land_hits.get(c.land_idx).copied().unwrap_or(false);
                c.land_idx += 1;
                height = c.heights.get(c.height_idx).copied().unwrap_or(0.0);
                c.height_idx += 1;
                let h0 = c.height0;
                let rg = c.range as f32;
                let skip = match c.mode {
                    0 => height < h0 - rg,
                    1 => height < h0 || height > h0 + rg,
                    2 => height > h0 - rg,
                    3 => height > h0 || height < h0 - rg,
                    4 => height < h0 + rg && height > h0 - rg,
                    5 => height > h0 + rg || height < h0 - rg,
                    _ => false,
                };
                if skip {
                    continue;
                }
                pos.2 = g_floor(height);
                let (mut dir, nrm) = if on_land {
                    (c.dir_land, c.nrm_land)
                } else {
                    (c.dir_world, c.nrm_world)
                };
                if c.flag_1e && c.flag_1c {
                    dir = nrm;
                } else if c.flag_1e && !c.flag_1c {
                    dir = normalize((nrm.0 + dir.0, nrm.1 + dir.1, nrm.2 + dir.2));
                }
                if dir.2 < min_z || dir.2 > max_z {
                    continue;
                }
                dir.0 = dir.0 * 0.5 + 0.5;
                if (dir.0 as f64) >= 0.97 {
                    dir.0 = 0.97;
                }
                dir.1 = dir.1 * 0.5 + 0.5;
                if (dir.1 as f64) >= 0.97 {
                    dir.1 = 0.97;
                }
                dir.2 = dir.2 * 0.5 + 0.5;
                if (dir.2 as f64) >= 0.97 {
                    dir.2 = 0.97;
                }
                pos.0 += dir.0;
                pos.1 += dir.1;
                pos.2 += dir.2;
                let col = if on_land { c.col_land } else { c.col_world };
                let shade = (col.0 as f64 * 0.31 + col.1 as f64 * 0.37 + col.2 as f64 * 0.32) as f32;
                c.stored.push((pos, shade));
                count += 1;
            }
        }
        if count > 0 {
            c.log.push(Ev3::Populate(count));
        }
    }
    c.heap_type = old_heap;
}

// ================= refresh_actor =================

#[derive(Clone, Copy)]
pub struct Item {
    pub name_present: bool,
    pub match_a: bool,
    pub match_b: bool,
}

pub struct RefCtx {
    pub has_node: bool,
    pub list_present: bool,
    pub extra_found: bool,
    pub extra_obj: bool,
    pub is_player_ref: bool,
    pub player_check: bool,
    pub byte_5ad: bool,
    pub byte_5ab: bool,
    pub script_first: bool,
    pub script_second: bool,
    pub script_normal: bool,
    pub is_actor: bool,
    pub process_present: bool,
    pub found_present: bool,
    pub seq_a_present: bool,
    pub seq_a_active: bool,
    pub seq_b_present: bool,
    pub seq_b_active: bool,
    pub items: Vec<Item>,
    pub obj_id: i32,
    pub data_present: bool,
    pub data_unk04: i32,
    pub game_flag: bool,
    pub g_flag: bool,
    pub log: Vec<Ev3>,
}

pub fn refresh_actor(c: &mut RefCtx) {
    if !c.has_node {
        return;
    }
    let mut obj = false;
    if c.list_present && c.extra_found {
        obj = c.extra_obj;
        c.log.push(Ev3::ExtraConsume);
        c.log.push(Ev3::FreeExtra);
    }
    let mut script: bool;
    if c.is_player_ref {
        if c.player_check && (c.byte_5ad || c.byte_5ab) {
            c.log.push(Ev3::PlayerReset);
        }
        script = c.script_first;
    } else {
        script = c.script_normal;
    }
    if c.is_player_ref {
        c.log.push(Ev3::MenuEvent);
        if c.script_first {
            c.log.push(Ev3::ScriptRun);
        }
        script = c.script_second;
        if c.player_check {
            c.log.push(Ev3::SoundA);
        }
        c.log.push(Ev3::SoundB);
    }
    let process = c.process_present;
    if script {
        c.g_flag = true;
        c.log.push(Ev3::FlagSet(true));
        c.log.push(Ev3::ScriptRun);
        c.g_flag = false;
        c.log.push(Ev3::FlagSet(false));
    } else {
        let mut active = false;
        if c.found_present {
            c.log.push(Ev3::RemoveFound);
        }
        if process {
            if c.seq_a_present && c.seq_a_active {
                active = true;
            } else if c.seq_b_present {
                active = false;
                for it in &c.items {
                    if it.name_present && it.match_a {
                        active = c.seq_b_active;
                        break;
                    }
                }
            }
        }
        if obj && active {
            c.log.push(Ev3::SoundPlay(c.obj_id));
        }
    }
    if process {
        if c.seq_a_present {
            c.log.push(Ev3::QueueSeqA);
            c.log.push(Ev3::SeqRefreshA);
        }
        if c.seq_b_present {
            for it in &c.items {
                if it.name_present && it.match_b {
                    c.log.push(Ev3::QueueSeqB);
                    c.log.push(Ev3::SeqRefreshB);
                    break;
                }
            }
        }
    }
    if !script && process && !c.game_flag {
        c.log.push(Ev3::ActorEvent0);
    }
    c.log.push(Ev3::NodeEvent);
    if process && c.data_present && c.data_unk04 != 0 {
        c.log.push(Ev3::ProcFlag);
    }
}
