pub fn g00a7b760_fn_0(env: &mut Env, self_: u32, arg1: i32, p1: u32, p2: u32, p3: u32, p4: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<u16>(self_ + 64) as i32) * (3 as i32)) as u32);
    env.set_fix::<u32>(p4, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<u32>(self_ + 72);
    env.set_fix::<u32>(p3, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(p2, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<u16>(self_ + 64);
    env.set_fix::<u16>(p1, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
