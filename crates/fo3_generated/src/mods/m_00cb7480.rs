pub fn g00cb7480_m_FUN_00cb7480_0(env: &mut Env, this_: u32, apHolder: u32, apDelta: u32) -> () {
    let mut n: u32 = 0;
    let mut dy: i32 = 0;
    let mut dx: i32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (dy as u16);
    env.set_fix::<u16>(n + 24, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (dx as u16);
    env.set_fix::<u16>(n + 20, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = ((env.fix::<u16>(n + 22) as u16) - ((env.fix::<i32>(apDelta + 8) as u16) as u16));
    env.set_fix::<u16>(n + 22, __t3);
    __pc = 2;
    }
    4 => {
    dx = ((env.fix::<u16>(n + 20) as i32) - (env.fix::<i32>(apDelta + 4) as i32));
    __pc = 3;
    }
    5 => {
    dy = ((env.fix::<u16>(n + 24) as i32) - (env.fix::<i32>(apDelta + 12) as i32));
    __pc = 4;
    }
    6 => {
    n = env.fix::<u32>((env.ptr_add((apHolder as u32), (40 as i64)) as u32));
    __pc = 5;
    }
    7 => {
    let __t4 = ((env.fix::<i32>(this_ + 20) as i32) - (env.fix::<i32>(apDelta + 12) as i32));
    env.set_fix::<i32>(this_ + 20, __t4);
    __pc = 6;
    }
    8 => {
    let __t5 = ((env.fix::<i32>(this_ + 16) as i32) - (env.fix::<i32>(apDelta + 8) as i32));
    env.set_fix::<i32>(this_ + 16, __t5);
    __pc = 7;
    }
    9 => {
    let __t6 = ((env.fix::<i32>(this_ + 12) as i32) - (env.fix::<i32>(apDelta + 4) as i32));
    env.set_fix::<i32>(this_ + 12, __t6);
    __pc = 8;
    }
    10 => {
    __pc = if (env.fix::<u32>((env.ptr_add((apHolder as u32), (40 as i64)) as u32)) != 0) { 9 } else { 0 };
    }
    _ => { break; }
    }
    }
}
