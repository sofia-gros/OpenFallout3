pub fn g009dc860_m_FUN_009dc860_0(env: &mut Env, this_: u32, out: u32) -> () {
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(this_ + 124);
    env.set_fix::<f32>(out + 44, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(this_ + 120);
    env.set_fix::<f32>(out + 40, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(this_ + 116);
    env.set_fix::<f32>(out + 36, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(this_ + 112);
    env.set_fix::<f32>(out + 32, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<f32>(this_ + 108);
    env.set_fix::<f32>(out + 28, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<f32>(this_ + 104);
    env.set_fix::<f32>(out + 24, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<f32>(this_ + 100);
    env.set_fix::<f32>(out + 20, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<f32>(this_ + 96);
    env.set_fix::<f32>(out + 16, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = env.fix::<f32>(this_ + 92);
    env.set_fix::<f32>(out + 12, __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = env.fix::<f32>(this_ + 88);
    env.set_fix::<f32>(out + 8, __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = env.fix::<f32>(this_ + 84);
    env.set_fix::<f32>(out + 4, __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = env.fix::<f32>(this_ + 80);
    env.set_fix::<f32>(out + 0, __t12);
    __pc = 11;
    }
    _ => { break; }
    }
    }
}
