pub fn g00603080_m_FUN_00603080_0(env: &mut Env, this_: u32, a: u32, b: u32, c: u32, d: f32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = d;
    env.set_fix::<f32>(this_ + 212, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = c;
    env.set_fix::<u32>(this_ + 208, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = b;
    env.set_fix::<u32>(this_ + 204, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = a;
    env.set_fix::<u32>(this_ + 200, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
