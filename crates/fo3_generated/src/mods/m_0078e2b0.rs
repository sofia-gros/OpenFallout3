pub fn g0078e2b0_m_FUN_0078e2b0_0(env: &mut Env, this_: u32) -> () {
    let mut i: u32 = 0;
    let mut o: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u32) < (env.fix::<u32>(this_ + 36) as u32)) { 5 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    __pc = if ((o != PTR_NULL) && g0078e2b0_vdisp_1(env, o)) { 3 } else { 1 };
    }
    5 => {
    o = env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((i as u32) * 4));
    __pc = 4;
    }
    6 => {
    i = env.fix::<u32>(this_ + 20);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g0078e2b0_vdisp_1(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
