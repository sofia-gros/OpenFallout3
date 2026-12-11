pub fn g00a7b6c0_fn_0(env: &mut Env, self_: u32, arg1: i32, ausValue: u16, apusBuffer: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((ausValue as i32) * (3 as i32)) as u32);
    env.set_fix::<u32>(self_ + 68, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = apusBuffer;
    env.set_fix::<u32>(self_ + 72, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = ausValue;
    env.set_fix::<u16>(self_ + 64, __t3);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if ((apusBuffer != env.fix::<u32>(self_ + 72)) && (env.fix::<u32>(self_ + 72) != PTR_NULL)) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
}
