pub fn g005aa060_m_FUN_005aa060_0(env: &mut Env, this_: u32, a: f32, b: i32, pair: u32, d: f32, e: bool, f: i32) -> () {
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = f;
    env.set_fix::<i32>(this_ + 28, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = e;
    env.set_fix::<bool>(this_ + 24, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 12, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (((pair as u32) >> ((8) as u32)) as u8);
    env.set_fix::<u8>(this_ + 17, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = b;
    env.set_fix::<i32>(this_ + 8, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = d;
    env.set_fix::<f32>(this_ + 20, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (pair as u8);
    env.set_fix::<u8>(this_ + 16, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = a;
    env.set_fix::<f32>(this_ + 4, __t8);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
