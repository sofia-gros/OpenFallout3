pub fn g00d45270_m_FUN_00d45270_0(env: &mut Env, this_: u32, value: u32) -> () {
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
    __pc = if (env.fix::<u32>(this_ + 16) != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00d45270_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
