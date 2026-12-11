pub fn g00721700_m_FUN_00721700_0(env: &mut Env, this_: u32) -> i32 {
    let mut p: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return g00721700_vdisp_1(env, p);
    __pc = 1;
    }
    3 => {
    __pc = if (p != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    p = env.fix::<u32>((env.ptr_add((this_ as u32), (-((44 as i64)))) as u32));
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00721700_vdisp_1(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
