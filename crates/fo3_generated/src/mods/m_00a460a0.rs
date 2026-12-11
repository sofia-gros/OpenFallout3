pub fn g00a460a0_m_FUN_00a460a0_0(env: &mut Env, this_: u32) -> u32 {
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let mut __pc: u32 = 5;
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
    return g00a460a0_vdisp_1(env, this_, x, y);
    __pc = 1;
    }
    3 => {
    __pc = if (((x as i32) >= (0 as i32)) && ((y as i32) >= (0 as i32))) { 2 } else { 1 };
    }
    4 => {
    y = env.fix::<i32>(env.fix::<u32>(this_ + 28) + 36);
    __pc = 3;
    }
    5 => {
    x = env.fix::<i32>(env.fix::<u32>(this_ + 28) + 32);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00a460a0_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
