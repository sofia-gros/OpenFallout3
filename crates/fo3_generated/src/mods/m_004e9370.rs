pub fn g004e9370_m_GetPoint_1(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.obj_base(15, 16);
    __pc = 0;
    }
    2 => {
    return (((env.fix::<i32>(this_ + 8) as i32) + (432 as i32)) as u32);
    __pc = 1;
    }
    3 => {
    __pc = if ((this_ != PTR_NULL) && (env.fix::<i32>(this_ + 8) != 0)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g004e9370_m_FUN_004e9370_0(env: &mut Env, this_: u32, out: u32) -> () {
    let mut point: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(point + 8);
    env.set_fix::<f32>(out + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(point + 4);
    env.set_fix::<f32>(out + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(point + 0);
    env.set_fix::<f32>(out + 0, __t3);
    __pc = 2;
    }
    4 => {
    point = g004e9370_m_GetPoint_1(env, this_);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
