pub fn g00a541e0_fn_1(env: &mut Env, pv: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (pv != 0) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00a541e0_m_FUN_00a541e0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00a541e0_vdisp_2(env: &mut Env, obj: u32, a0: u32, a1: u32, a2: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
