pub fn g006d6df0_m_Total_1(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<u32>(this_ + 16) as u32) + (env.fix::<u32>(this_ + 12) as u32)) as u32) + (env.fix::<u32>(this_ + 8) as u32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g006d6df0_fn_0(env: &mut Env, first: u32, second: u32) -> i32 {
    let mut a: u32 = 0;
    let mut b: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((a as u32) < (b as u32)) { 1 } else { 0 });
    __pc = 0;
    }
    2 => {
    return (-1);
    __pc = 1;
    }
    3 => {
    __pc = if ((a as u32) > (b as u32)) { 2 } else { 1 };
    }
    4 => {
    a = g006d6df0_m_Total_1(env, first);
    b = g006d6df0_m_Total_1(env, second);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
