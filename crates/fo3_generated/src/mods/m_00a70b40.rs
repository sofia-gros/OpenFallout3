pub fn g00a70b40_m_FUN_00a70b40_0(env: &mut Env, this_: u32, on: bool, out: u32) -> () {
    let mut n: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((n as u32) * (8 as u32));
    env.set_fix::<u32>(out + 0, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = n;
    env.set_fix::<u32>(out + 4, __t2);
    __pc = 1;
    }
    3 => {
    n = (env.fix::<i32>(this_ + 20) as u32);
    __pc = 2;
    }
    4 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(out + 0, __t3);
    __pc = 0;
    }
    5 => {
    let __t4 = (0 as u32);
    env.set_fix::<u32>(out + 4, __t4);
    __pc = 4;
    }
    6 => {
    __pc = if on { 3 } else { 5 };
    }
    _ => { break; }
    }
    }
}
