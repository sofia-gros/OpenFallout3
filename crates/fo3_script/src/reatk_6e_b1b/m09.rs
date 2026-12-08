//! その9: 値フラグ更新・照合・パッケージ適用。

#[derive(Debug, Clone, PartialEq)]
pub enum Ev {
    PackageBuild(u32),
    FlagSet(u32),
    FlagClear(u32),
    ChildCall(u32),
    FinalCall,
    DescriptorNew,
    DescriptorBind(u32),
    PackageSetDescriptor,
    DescriptorDrop,
    LocationNew,
    PackageSetLocation,
    LocationDrop,
    PackageType(u32),
    /// One call on the package's data block, carrying its argument.
    Field30Call(u32),
    /// The conversion call on the package's data block.
    Field30Convert(u32),
}

/// 0x006f90c0: 対象が無く、av が 16/22 以外なら何もしない。プロセスがあれば、
/// decrease（変化<0 かつ 新値<恒久値）でマスクを立て、increase（変化>0 かつ 新値>=恒久値）で落とす。
pub fn av_flag_update(
    set_flag: Option<&mut dyn FnMut(u32, bool)>,
    has_process: bool,
    av: i32,
    previous: f32,
    change: f32,
    permanent: f32,
) {
    if set_flag.is_none() || (av != 16 && av != 22) {
        return;
    }
    if !has_process {
        return;
    }
    let set_flag = set_flag.unwrap();
    let new_value = previous + change;
    let decrease = change < 0.0 && new_value < permanent;
    let increase = change > 0.0 && new_value >= permanent;
    if decrease {
        if av == 16 {
            set_flag(0x2000_0000, true);
        } else if av == 22 {
            set_flag(0x4000_0000, true);
        }
    } else if increase {
        if av == 16 {
            set_flag(0x2000_0000, false);
        } else if av == 22 {
            set_flag(0x4000_0000, false);
        }
    }
}

/// 0x006f91c0: 値所有者→アクター→文脈→現在値と辿り、現在値の flags から 0x10 を落とす。
pub fn clear_current_flag(context_value: Option<&mut u32>) {
    if let Some(flags) = context_value {
        *flags &= !0x10;
    }
}

/// 0x006f9b30: 子があり、項目の種別が1か7で、子の取得値が引数と一致すれば真。
pub fn child_value_match(child: Option<(Option<(u8, i32)>, i32)>, value: i32) -> bool {
    if let Some((item, got)) = child {
        if let Some((ty, _)) = item {
            if ty == 1 || ty == 7 {
                if got == value {
                    return true;
                }
            }
        }
    }
    false
}

/// 0x006f9b70: 文脈が無ければ偽。現行項目が該当種別で要求と一致すれば真。
/// それ以外は第一・第二・末尾の各項目の該当種別で判定する（短絡順）。
pub fn any_relevant(
    has_context: bool,
    active: Option<(u8, bool)>,
    first: Option<u8>,
    second: Option<u8>,
    last: Option<u8>,
) -> bool {
    if !has_context {
        return false;
    }
    if let Some((ty, matches)) = active {
        if (ty == 1 || ty == 7) && matches {
            return true;
        }
    }
    for item in [first, second, last] {
        if let Some(ty) = item {
            if ty == 1 || ty == 7 {
                return true;
            }
        }
    }
    false
}

/// 0x006f9c20: 自分が大域アクターでなければ、真偽の遷移で大域カウンタを増減し、値を保存する。
/// 戻り値: (新カウンタ, 保存値)
pub fn counter_flag_update(is_global_self: bool, current_flag: u8, param: u8, counter: i32) -> (i32, u8) {
    let mut counter = counter;
    let mut saved = current_flag;
    if !is_global_self {
        if param != 0 {
            if saved == 0 {
                counter += 1;
            }
        } else if saved != 0 {
            counter -= 1;
        }
        // The stored field keeps the raw byte, not a 0/1 normalisation
        // (VV-143).
        saved = param;
    }
    (counter, saved)
}

/// 0x006fa090: 保持者が値を欠く場合は仮想取得。値があればキャッシュ条件で分岐する。
pub fn cached_value(holder_value: Option<(bool, u32)>, virtual_get: &mut dyn FnMut() -> u32) -> u32 {
    // holder/value の有無は呼び出し側で畳んだ形: None = 保持者か値が無い
    match holder_value {
        None => virtual_get(),
        Some((uncached, cached)) => {
            if !uncached {
                cached
            } else {
                virtual_get()
            }
        }
    }
}

/// 0x006fa090 の所有者側ラッパー相当は cached_value に統合（保持者と値の両方が要る）。

/// 0x006fa160: フラグが立っていれば即帰る。子へ一連の呼び出しを行い、種別0x23のパッケージを
/// 組み立て（flags|=6、種別0x2b、場所オブジェクト設定）、データのフラグで 0x200000 を付け外しし、
/// 最後に子へ戻して適用し、大域の最終処理を呼ぶ。イベント列で順序を固定。
pub fn apply_package(flag: bool, part_valid: bool, data_flag: Option<bool>, param: u32, events: &mut Vec<Ev>) {
    if flag {
        return;
    }
    events.push(Ev::ChildCall(132));
    events.push(Ev::ChildCall(399));
    if part_valid {
        events.push(Ev::ChildCall(162));
    }
    events.push(Ev::PackageBuild(0x23));
    events.push(Ev::FlagSet(6));
    // Descriptor and location construction, the package type assignment,
    // and the three data-block calls were previously missing (VV-143).
    events.push(Ev::DescriptorNew);
    events.push(Ev::DescriptorBind(param));
    events.push(Ev::PackageSetDescriptor);
    events.push(Ev::DescriptorDrop);
    events.push(Ev::LocationNew);
    events.push(Ev::PackageSetLocation);
    events.push(Ev::LocationDrop);
    events.push(Ev::PackageType(0x2b));
    events.push(Ev::Field30Call(0));
    events.push(Ev::Field30Call(param));
    events.push(Ev::Field30Convert(0));
    if let Some(df) = data_flag {
        if df {
            events.push(Ev::FlagSet(0x200000));
        } else {
            events.push(Ev::FlagClear(0x200000));
        }
    }
    events.push(Ev::ChildCall(10));
    // The child also receives the slot-449 call carrying the owner itself
    // between the slot-10 and slot-189 calls (VV-145).
    events.push(Ev::ChildCall(449));
    events.push(Ev::ChildCall(189));
    events.push(Ev::FinalCall);
}

/// 0x006fa920: 結果が初期0の場合のみ判定する: プロセスがあればその部品フラグの bit28、
/// 無ければヘルパー取得値。結果0なら1を返し、それ以外は0。
pub fn inverted_query(process_flags: Option<Option<u32>>, helper: &mut dyn FnMut() -> u32) -> u32 {
    let mut result = 0u32;
    if result == 0 {
        if let Some(flags) = process_flags {
            result = match flags {
                None => 0,
                Some(f) => (f >> 0x1c) & 1,
            };
        } else {
            result = helper();
        }
        if result == 0 {
            return 1;
        }
    }
    0
}