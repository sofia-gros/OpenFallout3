pub fn g00a7b720_fn_0(env: &mut Env, self_: u32, arg1: i32, i: u16, i0: u32, i1: u32, i2: u32) -> () {
    let mut j: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u16>(env.fix::<u32>(self_ + 72) + ((((j as u32) + (2 as u32)) as u32) * 2));
    env.set_fix::<u16>(i2, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<u16>(env.fix::<u32>(self_ + 72) + ((((j as u32) + (1 as u32)) as u32) * 2));
    env.set_fix::<u16>(i1, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<u16>(env.fix::<u32>(self_ + 72) + ((j as u32) * 2));
    env.set_fix::<u16>(i0, __t3);
    __pc = 2;
    }
    4 => {
    j = (((i as i32) * (3 as i32)) as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
