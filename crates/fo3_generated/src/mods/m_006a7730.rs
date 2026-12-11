pub fn g006a7730_m_FUN_006b6c70_1(env: &mut Env, this_: u32) -> u32 {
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
    __pc = if g006a7730_vdisp_2(env, this_) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g006a7730_fn_0(env: &mut Env, h: u32) -> bool {
    let mut a: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (a != 0);
    __pc = 0;
    }
    2 => {
    a = ((if (h != PTR_NULL) { g006a7730_m_FUN_006b6c70_1(env, h) } else { (0 as u32) }) as u32);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g006a7730_vdisp_2(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
