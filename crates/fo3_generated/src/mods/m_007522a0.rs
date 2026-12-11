pub fn g007522a0_m_FUN_007522a0_0(env: &mut Env, this_: u32, src: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(src + ((3 as u32) * 4));
    env.set_fix::<f32>(this_ + 732, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(src + ((2 as u32) * 4));
    env.set_fix::<f32>(this_ + 728, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(src + ((1 as u32) * 4));
    env.set_fix::<f32>(this_ + 724, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(src + ((0 as u32) * 4));
    env.set_fix::<f32>(this_ + 720, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
