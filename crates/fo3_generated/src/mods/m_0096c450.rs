pub fn g0096c450_m_Transpose_0(env: &mut Env, this_: u32, s: u32) -> () {
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>((s + 16) + ((2 as u32) * 4));
    env.set_fix::<f32>(((this_ + 32) + ((1 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>((s + 32) + ((1 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((2 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>((s + 0) + ((2 as u32) * 4));
    env.set_fix::<f32>(((this_ + 32) + ((0 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>((s + 32) + ((0 as u32) * 4));
    env.set_fix::<f32>(((this_ + 0) + ((2 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<f32>((s + 0) + ((1 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((0 as u32) * 4)), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<f32>((s + 16) + ((0 as u32) * 4));
    env.set_fix::<f32>(((this_ + 0) + ((1 as u32) * 4)), __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = 0.0f32;
    env.set_fix::<f32>(((this_ + 0) + ((3 as u32) * 4)), __t7);
    let __t8 = __t7;
    env.set_fix::<f32>(((this_ + 16) + ((3 as u32) * 4)), __t8);
    let __t9 = __t8;
    env.set_fix::<f32>(((this_ + 32) + ((3 as u32) * 4)), __t9);
    __pc = 6;
    }
    8 => {
    let __t10 = env.fix::<f32>((s + 32) + ((2 as u32) * 4));
    env.set_fix::<f32>(((this_ + 32) + ((2 as u32) * 4)), __t10);
    __pc = 7;
    }
    9 => {
    let __t11 = env.fix::<f32>((s + 16) + ((1 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((1 as u32) * 4)), __t11);
    __pc = 8;
    }
    10 => {
    let __t12 = env.fix::<f32>((s + 0) + ((0 as u32) * 4));
    env.set_fix::<f32>(((this_ + 0) + ((0 as u32) * 4)), __t12);
    __pc = 9;
    }
    _ => { break; }
    }
    }
}
