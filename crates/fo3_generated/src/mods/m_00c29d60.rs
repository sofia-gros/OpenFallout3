pub fn g00c29d60_m_FUN_00c29d60_0(env: &mut Env, this_: u32, nValue: u32) -> () {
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
    __pc = if ((env.fix::<u8>(env.fix::<u32>(this_ + 60) + 20) as u8) != ((nValue as u8) as u8)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00c29d60_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
