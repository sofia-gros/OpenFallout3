pub fn g00d58d60_m_FUN_00d58d60_0(env: &mut Env, this_: u32, out: u32) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>((out + ((3 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(p + ((8 as u32) * 4));
    env.set_fix::<f32>((out + ((2 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(p + ((4 as u32) * 4));
    env.set_fix::<f32>((out + ((1 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(p + ((0 as u32) * 4));
    env.set_fix::<f32>((out + ((0 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    p = env.fix::<u32>(this_ + 64);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
