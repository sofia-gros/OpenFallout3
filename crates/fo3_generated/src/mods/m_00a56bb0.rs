pub fn g00a56bb0_m_FUN_00a56bb0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if ((!(env.g::<u8>(5) != 0)) && ((env.fix::<u32>(env.fix::<u32>(this_ + 16) + 4) as u32) > (1 as u32))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
}

pub fn g00a56bb0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00a56bb0_vdisp_2(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
