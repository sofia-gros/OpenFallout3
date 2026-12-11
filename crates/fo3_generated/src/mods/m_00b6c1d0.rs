pub fn g00b6c1d0_m_FUN_00b6c1d0_0(env: &mut Env, this_: u32) -> i32 {
    let mut piVar1: u32 = 0;
    let mut iVar2: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>(env.ptr_add(iVar2, (((3 as i64)) * 4)));
    __pc = 0;
    }
    2 => {
    return 0;
    __pc = 1;
    }
    3 => {
    __pc = if (iVar2 == 0) { 2 } else { 1 };
    }
    4 => {
    iVar2 = g00b6c1d0_vdisp_1(env, (piVar1 as u32), 0);
    __pc = 3;
    }
    5 => {
    return 0;
    __pc = 4;
    }
    6 => {
    __pc = if (piVar1 == 0) { 5 } else { 4 };
    }
    7 => {
    piVar1 = g00b6c1d0_vdisp_2(env, this_);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00b6c1d0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g00b6c1d0_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
