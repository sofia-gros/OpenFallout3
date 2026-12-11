pub fn g00a2cc40_fn_0(env: &mut Env, afThreshold: f32, apFirst: u32, apSecond: u32, apResult: u32) -> () {
    let mut src: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u8>(src);
    env.set_fix::<u8>(apResult, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (apFirst + 4);
    src = __t2;
    __pc = 1;
    }
    3 => {
    __pc = if ((afThreshold as f64) < (1.0f32 as f64)) { 2 } else { 1 };
    }
    4 => {
    src = (apSecond + 4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
