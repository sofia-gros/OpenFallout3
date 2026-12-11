pub fn g00aa21e0_m_FUN_00aa21e0_0(env: &mut Env, this_: u32) -> () {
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
    __pc = if (env.fix::<u32>(this_ + 0) != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    __pc = if (env.fix::<u8>(this_ + 4) != 0) { 2 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00aa21e0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
