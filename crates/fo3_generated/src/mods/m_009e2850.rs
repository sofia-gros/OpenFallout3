pub fn g009e2850_m_FUN_009e2850_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    let __t1 = false;
    env.set_fix::<bool>(this_ + 30, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = false;
    env.set_fix::<bool>(this_ + 32, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = true;
    env.set_fix::<bool>(this_ + 31, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = true;
    env.set_fix::<bool>(this_ + 29, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = true;
    env.set_fix::<bool>(this_ + 28, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = 0.0f32;
    env.set_fix::<f32>(this_ + 12, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = 0.05f32;
    env.set_fix::<f32>(this_ + 8, __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = 0.05f32;
    env.set_fix::<f32>(this_ + 4, __t8);
    __pc = 8;
    }
    10 => {
    let __t9 = 0.05f32;
    env.set_fix::<f32>(this_ + 0, __t9);
    __pc = 9;
    }
    11 => {
    let __t10 = env.g::<f32>(44);
    env.set_fix::<f32>(this_ + 20, __t10);
    __pc = 10;
    }
    12 => {
    let __t11 = env.g::<f32>(43);
    env.set_fix::<f32>(this_ + 16, __t11);
    __pc = 11;
    }
    13 => {
    let __t12 = 0.3f32;
    env.set_fix::<f32>(this_ + 24, __t12);
    __pc = 12;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
