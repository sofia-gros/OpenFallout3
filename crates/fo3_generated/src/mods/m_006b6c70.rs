pub fn g006b6c70_m_FUN_006b6c70_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return (this_ as u32);
    __pc = 1;
    }
    3 => {
    __pc = if g006b6c70_vdisp_1(env, this_) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g006b6c70_vdisp_1(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
