pub fn g00a2cc10_fn_0(env: &mut Env, dst: u32, src: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i8>(src + 4);
    env.set_fix::<i8>(dst + 4, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(src + 0);
    env.set_fix::<f32>(dst + 0, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
