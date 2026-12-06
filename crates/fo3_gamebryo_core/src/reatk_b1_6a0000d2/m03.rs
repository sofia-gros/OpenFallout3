//! その3: リージョン環境音の更新。
//! 音響ライブラリへの副作用はイベントとして記録し、乱数・時刻・設定値は seam で受ける。

/// 環境音の保持状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AudioState {
    pub has_nothing: bool,
    pub has_region: bool,
    pub muted: bool,
    pub last_tick: u32,
    pub underwater: bool,
}

/// 音エントリ1件の入力。
#[derive(Clone, Debug)]
pub struct SoundEntry {
    pub id: u32,
    pub begin: u32,
    pub end: u32,
    pub data_flags: u32,
    pub weather_flags: u32,
    pub chance: u32,
    pub has_sound: bool,
    pub looping: bool,
    pub weather_present: bool,
    pub weather_value: u32,
    pub chance_roll: bool,
    pub rand_a: u32,
    pub rand_b: u32,
    pub sign_a: bool,
    pub sign_b: bool,
    pub loop_found: bool,
    pub handle_playing: bool,
    pub handle_started: bool,
}

/// ループ再生マップの既存エントリ。
#[derive(Clone, Debug)]
pub struct LoopEntry {
    pub key: u32,
    pub handle_playing: bool,
}

/// 環境音更新の入力。
#[derive(Clone, Debug)]
pub struct AudioInput {
    pub submerged: bool,
    pub player_present: bool,
    pub cell_present: bool,
    pub cell_region: bool,
    pub nothing_created: bool,
    pub has_region_data: bool,
    pub sky_present: bool,
    pub time: f32,
    pub tick_now: u32,
    pub env: i32,
    pub sounds: Vec<SoundEntry>,
    pub region_sounds: Vec<SoundEntry>,
    pub loop_entries: Vec<LoopEntry>,
    pub loop_vol: f32,
    pub fade_vol: f32,
    pub listener_present: bool,
    pub listener_pos: [f32; 3],
    pub player_pos: [f32; 3],
}

/// 0x006bde30: 無音サウンドの遅延生成、リージョン解決、水中ループ、
/// 環境設定、子更新の後、500ms 超過時にエントリ走査とループ掃引を行う。
/// 掃引でキーが見つかった場合は原典が進行不能（未定義動作）となるため、
/// その時点で記録して止める（MAPPING 参照）。
pub fn region_audio_update(
    inp: AudioInput,
    st: &mut AudioState,
    event: &mut dyn FnMut(&str),
) {
    if !st.has_nothing {
        event("lookup_nothing");
        if inp.nothing_created {
            st.has_nothing = true;
            event("register_nothing");
        }
    }
    if !st.has_region && inp.player_present && inp.cell_present && inp.cell_region {
        event("resolve_region");
        st.has_region = true;
    } else if !inp.player_present || !inp.cell_present {
        event("stop_sound");
    }
    // リージョン解決の後にサウンド一覧を差し替える（原典の順序）。
    let sounds: &Vec<SoundEntry> = if st.has_region && inp.has_region_data {
        &inp.region_sounds
    } else {
        &inp.sounds
    };
    let env_value = if st.has_region { inp.env } else { 0 };
    event(&format!("set_env:{}", env_value));
    if inp.submerged && inp.cell_present && !st.underwater {
        event("uw_create");
        st.underwater = true;
        event("uw_set_loop_false");
    } else if (!inp.submerged || !inp.cell_present) && st.underwater {
        event("uw_fade:300");
        st.underwater = false;
    }
    event("update_children");
    if st.muted {
        return;
    }
    let time = if inp.sky_present { inp.time } else { 0.0 };
    event(&format!("set_time:{}", time));
    let diff = (inp.tick_now.wrapping_sub(st.last_tick) as i32).abs();
    if diff > 500 && !sounds.is_empty() {
        for entry in sounds.iter() {
            if !entry.has_sound {
                continue;
            }
            let start = entry.begin as f32 * 0.09375;
            let end = entry.end as f32 * 0.09375;
            let mut allowed = true;
            if inp.sky_present {
                if (entry.weather_flags & 0xffff) != 0 && entry.weather_present {
                    let weather = entry.weather_value;
                    if ((entry.weather_flags & 0xffff) & weather) == 0 && weather != 0 {
                        allowed = false;
                    }
                }
                if (end - start).abs() >= 0.09375 {
                    if (start < end && (start > time || end < time))
                        || (start > end && start > time && end < time)
                    {
                        allowed = false;
                    }
                }
            }
            if entry.looping && !entry.loop_found && allowed {
                event(&format!("loop_create:{}", entry.id));
                let vol = (inp.loop_vol * 1000.0) as u32;
                event(&format!("loop_vol:{}", vol));
            } else if entry.looping && entry.loop_found {
                if entry.handle_playing && !allowed {
                    let vol = (inp.fade_vol * 1000.0) as u32;
                    event(&format!("loop_fade:{}", vol));
                    event(&format!("loop_remove:{}", entry.id));
                    event("loop_delete");
                } else if entry.handle_started && !entry.handle_playing && allowed {
                    let vol = (inp.loop_vol * 1000.0) as u32;
                    event(&format!("loop_vol:{}", vol));
                }
            } else if !entry.looping && allowed {
                let probability = entry.chance as f32 / 20_000_000.0;
                let _ = probability;
                if entry.chance_roll {
                    if (entry.data_flags & 0x40) != 0 {
                        event("play:0x11101");
                    } else {
                        event("play:0x11102");
                    }
                    let mut location = inp.player_pos;
                    if inp.listener_present {
                        location = inp.listener_pos;
                    }
                    let mut x = (entry.rand_a % 650 + 100) as f32;
                    let mut y = (entry.rand_b % 650 + 100) as f32;
                    if entry.sign_a {
                        x = -x;
                    }
                    if entry.sign_b {
                        y = -y;
                    }
                    location[0] += x;
                    location[1] += y;
                    location[2] += 256.0;
                    event(&format!(
                        "play_at:{},{},{}",
                        location[0] as i32, location[1] as i32, location[2] as i32
                    ));
                    event("play_set_loop_false");
                }
            }
        }
        // ループ掃引: 原典はカーソルを初期化せず継続し、keep が立った反復では
        // 位置が進まない（未定義動作）。定義済み範囲だけを再現する。
        let mut cursor_ids: Vec<u32> = sounds.iter().map(|s| s.id).collect();
        for le in inp.loop_entries.iter() {
            let found = {
                let pos = cursor_ids.iter().position(|id| *id == le.key);
                match pos {
                    Some(p) => {
                        cursor_ids.drain(..=p);
                        true
                    }
                    None => false,
                }
            };
            if found {
                event("sweep_hang_ub");
                break;
            }
            event(&format!("loop_remove:{}", le.key));
            event("loop_fade_setting");
            event("loop_delete");
        }
        st.last_tick = inp.tick_now;
    } else if sounds.is_empty() && !inp.loop_entries.is_empty() {
        for le in inp.loop_entries.iter() {
            event(&format!("loop_remove:{}", le.key));
            let _ = le;
            event("loop_fade:300");
            event("loop_delete");
        }
    }
}
