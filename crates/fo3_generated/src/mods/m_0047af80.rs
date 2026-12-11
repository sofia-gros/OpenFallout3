pub fn g0047af80_m_FUN_0047af80_0(env: &mut Env, this_: u32, mut aiShiftX: i32, mut aiShiftY: i32) -> () {
    let mut j: u32 = 0;
    let mut i: u32 = 0;
    let mut __pc: u32 = 51;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if ((aiShiftY as i32) != (0 as i32)) { 22 } else { 0 };
    }
    2 => {
    aiShiftY = ((aiShiftY) + 1);
    __pc = 1;
    }
    3 => {
    j = ((j) + 1);
    __pc = 4;
    }
    4 => {
    __pc = if ((j as u32) < (env.fix::<u32>(this_ + 12) as u32)) { 10 } else { 2 };
    }
    5 => {
    __pc = 3;
    }
    6 => {
    i = ((i) - 1);
    __pc = 7;
    }
    7 => {
    __pc = if ((i as u32) > (0 as u32)) { 8 } else { 5 };
    }
    8 => {
    __pc = 6;
    }
    9 => {
    __pc = 7;
    }
    10 => {
    let __t1 = ((env.fix::<u32>(this_ + 12) as u32) - (1 as u32));
    i = __t1;
    __pc = 9;
    }
    11 => {
    let __t2 = (0 as u32);
    j = __t2;
    __pc = 4;
    }
    12 => {
    aiShiftY = ((aiShiftY) - 1);
    __pc = 1;
    }
    13 => {
    j = ((j) + 1);
    __pc = 14;
    }
    14 => {
    __pc = if ((j as u32) < (env.fix::<u32>(this_ + 12) as u32)) { 20 } else { 12 };
    }
    15 => {
    __pc = 13;
    }
    16 => {
    i = ((i) + 1);
    __pc = 17;
    }
    17 => {
    __pc = if ((i as u32) < (((env.fix::<u32>(this_ + 12) as u32) - (1 as u32)) as u32)) { 18 } else { 15 };
    }
    18 => {
    __pc = 16;
    }
    19 => {
    __pc = 17;
    }
    20 => {
    let __t3 = (0 as u32);
    i = __t3;
    __pc = 19;
    }
    21 => {
    let __t4 = (0 as u32);
    j = __t4;
    __pc = 14;
    }
    22 => {
    __pc = if ((aiShiftY as i32) < (0 as i32)) { 11 } else { 21 };
    }
    23 => {
    __pc = if ((aiShiftX as i32) != (0 as i32)) { 44 } else { 1 };
    }
    24 => {
    aiShiftX = ((aiShiftX) + 1);
    __pc = 23;
    }
    25 => {
    i = ((i) + 1);
    __pc = 26;
    }
    26 => {
    __pc = if ((i as u32) < (env.fix::<u32>(this_ + 12) as u32)) { 32 } else { 24 };
    }
    27 => {
    __pc = 25;
    }
    28 => {
    j = ((j) - 1);
    __pc = 29;
    }
    29 => {
    __pc = if ((j as u32) > (0 as u32)) { 30 } else { 27 };
    }
    30 => {
    __pc = 28;
    }
    31 => {
    __pc = 29;
    }
    32 => {
    let __t5 = ((env.fix::<u32>(this_ + 12) as u32) - (1 as u32));
    j = __t5;
    __pc = 31;
    }
    33 => {
    let __t6 = (0 as u32);
    i = __t6;
    __pc = 26;
    }
    34 => {
    aiShiftX = ((aiShiftX) - 1);
    __pc = 23;
    }
    35 => {
    i = ((i) + 1);
    __pc = 36;
    }
    36 => {
    __pc = if ((i as u32) < (env.fix::<u32>(this_ + 12) as u32)) { 42 } else { 34 };
    }
    37 => {
    __pc = 35;
    }
    38 => {
    j = ((j) + 1);
    __pc = 39;
    }
    39 => {
    __pc = if ((j as u32) < (((env.fix::<u32>(this_ + 12) as u32) - (1 as u32)) as u32)) { 40 } else { 37 };
    }
    40 => {
    __pc = 38;
    }
    41 => {
    __pc = 39;
    }
    42 => {
    let __t7 = (0 as u32);
    j = __t7;
    __pc = 41;
    }
    43 => {
    let __t8 = (0 as u32);
    i = __t8;
    __pc = 36;
    }
    44 => {
    __pc = if ((aiShiftX as i32) < (0 as i32)) { 33 } else { 43 };
    }
    45 => {
    return;
    __pc = 23;
    }
    46 => {
    __pc = 45;
    }
    47 => {
    __pc = if (((((aiShiftX).wrapping_abs() as u32) as u32) >= (env.fix::<u32>(this_ + 12) as u32)) || ((((aiShiftY).wrapping_abs() as u32) as u32) >= (env.fix::<u32>(this_ + 12) as u32))) { 46 } else { 23 };
    }
    48 => {
    let __t9 = ((env.fix::<i32>(this_ + 8) as i32) + (aiShiftY as i32));
    env.set_fix::<i32>(this_ + 8, __t9);
    __pc = 47;
    }
    49 => {
    let __t10 = ((env.fix::<i32>(this_ + 4) as i32) + (aiShiftX as i32));
    env.set_fix::<i32>(this_ + 4, __t10);
    __pc = 48;
    }
    50 => {
    i = (0 as u32);
    __pc = 49;
    }
    51 => {
    j = (0 as u32);
    __pc = 50;
    }
    _ => { break; }
    }
    }
}

pub fn g0047af80_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g0047af80_vdisp_2(env: &mut Env, obj: u32, a0: u32, a1: u32, a2: u32, a3: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g0047af80_vdisp_3(env: &mut Env, obj: u32, a0: u32, a1: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g0047af80_vdisp_4(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
