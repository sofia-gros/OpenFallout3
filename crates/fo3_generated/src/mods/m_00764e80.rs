pub fn g00764e80_m_FUN_00764e80_0(env: &mut Env, this_: u32) -> () {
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
    __pc = if (env.fix::<u32>(this_ + 96) != PTR_NULL) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00764e80_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
