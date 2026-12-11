pub fn g00a734c0_m_RemoveAll_1(env: &mut Env, this_: u32) -> () {
    let mut i: u16 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u16);
    env.set_fix::<u16>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u16);
    env.set_fix::<u16>(this_ + 10, __t2);
    __pc = 1;
    }
    3 => {
    let __t4 = i;
    i = ((__t4) + 1);
    __pc = 4;
    }
    4 => {
    __pc = if ((i as u16) < (env.fix::<u16>(this_ + 10) as u16)) { 5 } else { 2 };
    }
    5 => {
    let __t3 = 0;
    env.set_fix::<i32>((env.fix::<u32>(this_ + 4) + ((i as u32) * 4)), __t3);
    __pc = 3;
    }
    6 => {
    i = (0 as u16);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g00a734c0_m_FUN_00a734c0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 24, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t2 = (0 as u16);
    env.set_fix::<u16>(this_ + 12, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 20, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = 0;
    env.set_fix::<i32>(this_ + 16, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = 0;
    env.set_fix::<i32>(this_ + 8, __t5);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
