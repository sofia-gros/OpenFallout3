pub fn g008a68a0_fn_0(env: &mut Env, dst: u32, src: u32) -> () {
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(src + ((6 as u32) * 4));
    env.set_fix::<f32>((dst + ((6 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(src + ((5 as u32) * 4));
    env.set_fix::<f32>((dst + ((5 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(src + ((4 as u32) * 4));
    env.set_fix::<f32>((dst + ((4 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(src + ((3 as u32) * 4));
    env.set_fix::<f32>((dst + ((3 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<f32>(src + ((2 as u32) * 4));
    env.set_fix::<f32>((dst + ((2 as u32) * 4)), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<f32>(src + ((1 as u32) * 4));
    env.set_fix::<f32>((dst + ((1 as u32) * 4)), __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<f32>(src + ((0 as u32) * 4));
    env.set_fix::<f32>((dst + ((0 as u32) * 4)), __t7);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
