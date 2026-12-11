pub fn g00a6db50_m_Set_0(env: &mut Env, this_: u32, a: f32, b: f32, c: f32, d: f32) -> u32 {
    let mut __pc: u32 = 5;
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
    let __t1 = d;
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = c;
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = b;
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = a;
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
