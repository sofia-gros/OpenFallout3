pub fn g00a26f80_fn_0(env: &mut Env, afDest: u32, afSrc: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(afSrc + ((3 as u32) * 4));
    env.set_fix::<f32>((afDest + ((3 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(afSrc + ((2 as u32) * 4));
    env.set_fix::<f32>((afDest + ((2 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(afSrc + ((1 as u32) * 4));
    env.set_fix::<f32>((afDest + ((1 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(afSrc + ((0 as u32) * 4));
    env.set_fix::<f32>((afDest + ((0 as u32) * 4)), __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
