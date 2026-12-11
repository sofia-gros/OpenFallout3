pub fn g00512a80_m_IsSet_1(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((env.fix::<u32>(this_ + 8) as u32) >> ((20) as u32)) as u32) & (1 as u32)) != 0);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00512a80_fn_0(env: &mut Env, object: u32, a: u32, b: u32, result: u32) -> bool {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    let __t1 = 1.0f64;
    env.set_fix::<f64>(result, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if g00512a80_m_IsSet_1(env, object) { 2 } else { 1 };
    }
    4 => {
    let __t2 = 0.0f64;
    env.set_fix::<f64>(result, __t2);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
