pub fn g00818de0_m_TestAgainst_0(env: &mut Env, this_: u32, other: u32, a2: i32, a3: i32, a4: i32, a5: i32, a6: i32, a7: i32, a8: i32) -> i32 {
    let mut mine: u32 = 0;
    let mut iMine: i32 = 0;
    let mut t: i32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g00818de0_vdisp_1(env, mine, env.fix::<u32>(other + 8), a2, a3, a4, a5, a6, a7, iMine, t, a8);
    __pc = 0;
    }
    2 => {
    t = env.fix::<i32>(other + 80);
    __pc = 1;
    }
    3 => {
    iMine = env.fix::<i32>(this_ + 80);
    __pc = 2;
    }
    4 => {
    mine = env.fix::<u32>(this_ + 8);
    __pc = 3;
    }
    5 => {
    return 0;
    __pc = 4;
    }
    6 => {
    __pc = if (this_ == other) { 5 } else { 4 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00818de0_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: i32, a2: i32, a3: i32, a4: i32, a5: i32, a6: i32, a7: i32, a8: i32, a9: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
