pub fn g00a4fe80_fn_0(env: &mut Env, self_: u32, arg1: i32, kControlHandle: u32, usChannel: u16) -> () {
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = kControlHandle;
    env.set_fix::<u32>(self_ + 68, __t1);
    __pc = 1;
    }
    3 => {
    __pc = 0;
    }
    4 => {
    let __t2 = kControlHandle;
    env.set_fix::<u32>(self_ + 64, __t2);
    __pc = 3;
    }
    5 => {
    __pc = 0;
    }
    6 => {
    let __t3 = kControlHandle;
    env.set_fix::<u32>(self_ + 60, __t3);
    __pc = 5;
    }
    7 => {
    let __sw: i64 = ((usChannel as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 6 } else if __sw == ((1 as i64) as i64) { 4 } else if __sw == ((2 as i64) as i64) { 2 } else { 0 };
    }
    _ => { break; }
    }
    }
}
