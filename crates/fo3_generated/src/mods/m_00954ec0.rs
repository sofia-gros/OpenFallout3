pub fn g00954ec0_m_FUN_00954ec0_0(env: &mut Env, this_: u32) -> () {
    let mut count: i32 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u8);
    env.set_fix::<u8>(this_ + 41, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u8);
    env.set_fix::<u8>(this_ + 40, __t2);
    __pc = 1;
    }
    3 => {
    i = ((i) + 1);
    __pc = 4;
    }
    4 => {
    __pc = if ((i as i32) < (count as i32)) { 5 } else { 2 };
    }
    5 => {
    let __t3 = 3;
    env.set_fix::<i32>((env.fix::<u32>(this_ + 28) + ((i as u32) * 4)), __t3);
    __pc = 3;
    }
    6 => {
    i = 0;
    __pc = 4;
    }
    7 => {
    count = env.fix::<i32>(env.fix::<u32>(this_ + 0) + 16);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
