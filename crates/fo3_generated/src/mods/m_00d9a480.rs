pub fn g00d9a480_m_FUN_007ee180_2(env: &mut Env, this_: u32, a: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((a as i32) == (env.fix::<i32>(this_ + 8) as i32)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00d9a480_m_FUN_00d9a480_0(env: &mut Env, this_: u32, pkArg: u32) -> f32 {
    let mut pkVt: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g00d9a480_vdisp_1(env, pkVt, pkArg);
    __pc = 0;
    }
    2 => {
    __pc = if (pkVt != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    pkVt = (env.fix::<i32>(this_ + 12) as u32);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00d9a480_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> f32 {
    let __v = env.fix::<u32>(obj);

    0.0
}
