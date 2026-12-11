pub fn g00a3afd0_m_FUN_00a3afd0_0(env: &mut Env, this_: u32, p: u32) -> () {
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(p + 28);
    env.set_fix::<f32>(this_ + 4, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(p + 28);
    env.set_fix::<f32>((this_ + 16) + 28, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(p + 24);
    env.set_fix::<f32>((this_ + 16) + 24, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(p + 20);
    env.set_fix::<f32>((this_ + 16) + 20, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<f32>(p + 16);
    env.set_fix::<f32>((this_ + 16) + 16, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<f32>(p + 12);
    env.set_fix::<f32>((this_ + 16) + 12, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<f32>(p + 8);
    env.set_fix::<f32>((this_ + 16) + 8, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<f32>(p + 4);
    env.set_fix::<f32>((this_ + 16) + 4, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = env.fix::<f32>(p + 0);
    env.set_fix::<f32>((this_ + 16) + 0, __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = true;
    env.set_fix::<bool>(this_ + 8, __t10);
    __pc = 9;
    }
    11 => {
    __pc = if ((!env.fix::<bool>(this_ + 8)) || ((env.fix::<f32>(p + 28) as f64) < (env.fix::<f32>((this_ + 16) + 28) as f64))) { 10 } else { 0 };
    }
    _ => { break; }
    }
    }
}
