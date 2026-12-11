pub fn g006c65c0_fn_1(env: &mut Env, head: u32, mut current: u32) -> i32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((env.fix::<u32>(head + 0) != 0)) as i32);
    __pc = 0;
    }
    2 => {
    let __t1 = head;
    current = __t1;
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g006c65c0_m_FUN_006c65c0_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g006c65c0_fn_1(env, (this_ + 0), env.fix::<u32>(this_ + 8));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
