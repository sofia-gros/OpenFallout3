pub fn g0076dc80_m_FUN_0076dc80_0(env: &mut Env, this_: u32) -> f32 {
    let mut value: f32 = 0.0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return value;
    __pc = 0;
    }
    2 => {
    let __t1 = env.g::<f32>(24);
    value = __t1;
    __pc = 1;
    }
    3 => {
    return value;
    __pc = 2;
    }
    4 => {
    let __t2 = env.g::<f32>(23);
    value = __t2;
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u8>(this_ + 1448) != 0) { 4 } else { 2 };
    }
    6 => {
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
