pub fn g0097dca0_m_FUN_0097dca0_0(env: &mut Env, this_: u32, mut i: i32) -> i32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return i;
    __pc = 0;
    }
    2 => {
    let __t1 = (-1);
    i = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((i as i32) >= (env.fix::<i32>(this_ + 12) as i32)) { 2 } else { 1 };
    }
    4 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
