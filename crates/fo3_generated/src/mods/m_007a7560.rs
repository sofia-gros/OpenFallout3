pub fn g007a7560_m_FUN_007a7560_0(env: &mut Env, this_: u32, x: i32) -> u32 {
    let mut i: u32 = 0;
    let mut p: u32 = 0;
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
    __pc = if ((i as u32) < (env.fix::<u16>(this_ + 10) as u32)) { 6 } else { 1 };
    }
    4 => {
    return p;
    __pc = 2;
    }
    5 => {
    __pc = if ((p != PTR_NULL) && ((env.fix::<i32>(p + 4) as i32) == (x as i32))) { 4 } else { 2 };
    }
    6 => {
    p = env.fix::<u32>(env.fix::<u32>(this_ + 4) + ((i as u32) * 4));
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
