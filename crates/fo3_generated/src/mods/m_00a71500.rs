pub fn g00a71500_m_FUN_00a71500_0(env: &mut Env, this_: u32, unused: i32, out: u32) -> () {
    let mut n: i32 = 0;
    let mut a: i32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((((((n as i32) + (3 as i32)) as i32) & ((!3) as i32)) as i32) + (((((a as i32) + (((n as i32) * (2 as i32)) as i32)) as i32) * (8 as i32)) as i32));
    env.set_fix::<i32>(out + 0, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = a;
    env.set_fix::<i32>(out + 4, __t2);
    __pc = 1;
    }
    3 => {
    a = ((n as i32) * (6 as i32));
    __pc = 2;
    }
    4 => {
    n = env.fix::<i32>(this_ + 28);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
