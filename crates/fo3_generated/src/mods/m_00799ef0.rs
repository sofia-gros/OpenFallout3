pub fn g00799ef0_m_FUN_00799e40_1(env: &mut Env, this_: u32, type_: i32) -> u32 {
    let mut i: u32 = 0;
    let mut e: u32 = 0;
    let mut __pc: u32 = 7;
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
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (env.fix::<u32>(this_ + 148) as u32)) { 6 } else { 1 };
    }
    4 => {
    return e;
    __pc = 2;
    }
    5 => {
    __pc = if ((g00799ef0_vdisp_2(env, e) as i32) == (type_ as i32)) { 4 } else { 2 };
    }
    6 => {
    e = env.fix::<u32>(env.fix::<u32>(this_ + 144) + ((i as u32) * 4));
    __pc = 5;
    }
    7 => {
    i = (0 as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00799ef0_m_FUN_00799ef0_0(env: &mut Env, this_: u32) -> i8 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((g00799ef0_m_FUN_00799e40_1(env, this_, 5) != 0)) as i8);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00799ef0_vdisp_2(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
