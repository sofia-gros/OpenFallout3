pub fn g00766b50_m_FUN_00766b50_0(env: &mut Env, this_: u32, on: bool) -> () {
    let mut r: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(r + 660) as u32) | (2048 as u32));
    env.set_fix::<u32>(r + 660, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.fix::<u32>(r + 660) as u32) & ((!2048 as u32) as u32));
    env.set_fix::<u32>(r + 660, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if on { 1 } else { 2 };
    }
    4 => {
    __pc = if (r != PTR_NULL) { 3 } else { 0 };
    }
    5 => {
    r = g00766b50_vdisp_1(env, env.fix::<u32>(this_ + 96));
    __pc = 4;
    }
    6 => {
    __pc = if (env.fix::<u32>(this_ + 96) != PTR_NULL) { 5 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00766b50_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
