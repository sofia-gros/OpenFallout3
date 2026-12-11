pub fn g009e1aa0_m_FUN_009e1aa0_0(env: &mut Env, this_: u32, first: u32, second: u32) -> () {
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(second + ((3 as u32) * 4));
    env.set_fix::<f32>(this_ + 60, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(second + ((2 as u32) * 4));
    env.set_fix::<f32>(this_ + 56, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(second + ((1 as u32) * 4));
    env.set_fix::<f32>(this_ + 52, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(second + ((0 as u32) * 4));
    env.set_fix::<f32>(this_ + 48, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<f32>(first + ((3 as u32) * 4));
    env.set_fix::<f32>(this_ + 44, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<f32>(first + ((2 as u32) * 4));
    env.set_fix::<f32>(this_ + 40, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<f32>(first + ((1 as u32) * 4));
    env.set_fix::<f32>(this_ + 36, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<f32>(first + ((0 as u32) * 4));
    env.set_fix::<f32>(this_ + 32, __t8);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
