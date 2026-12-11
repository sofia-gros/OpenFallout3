pub fn g00475680_m_FUN_00475680_0(env: &mut Env, this_: u32, dst: u32) -> () {
    let mut a: f32 = 0.0;
    let mut b: f32 = 0.0;
    let mut c: f32 = 0.0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = c;
    env.set_fix::<f32>((dst + ((3 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = b;
    env.set_fix::<f32>((dst + ((2 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = a;
    env.set_fix::<f32>((dst + ((1 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(this_ + 0);
    env.set_fix::<f32>((dst + ((0 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    c = env.fix::<f32>(this_ + 12);
    __pc = 4;
    }
    6 => {
    b = env.fix::<f32>(this_ + 8);
    __pc = 5;
    }
    7 => {
    a = env.fix::<f32>(this_ + 4);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
