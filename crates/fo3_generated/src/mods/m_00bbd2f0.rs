pub fn g00bbd2f0_m_FUN_00bbd2f0_0(env: &mut Env, this_: u32, a: f32, b: f32, c: f32, d: f32, e: f32) -> u32 {
    let mut __pc: u32 = 7;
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
    let __t1 = e;
    env.set_fix::<f32>(this_ + 16, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = d;
    env.set_fix::<f32>(this_ + 12, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = c;
    env.set_fix::<f32>(this_ + 8, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = b;
    env.set_fix::<f32>(this_ + 4, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = (5 as u32);
    env.set_fix::<u32>(this_ + 20, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = a;
    env.set_fix::<f32>(this_ + 0, __t6);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
