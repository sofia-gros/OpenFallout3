pub fn g00ba1440_m_FUN_00ba1440_0(env: &mut Env, this_: u32) -> f32 {
    let mut result: f32 = 0.0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<f32>((env.ptr_add((env.fix::<u32>(this_ + 52) as u32), (16 as i64)) as u32));
    result = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<f32>((env.ptr_add((env.fix::<u32>(this_ + 0) as u32), (20 as i64)) as u32));
    result = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if (env.fix::<u32>(this_ + 52) != 0) { 2 } else { 3 };
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
