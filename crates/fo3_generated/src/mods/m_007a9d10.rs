pub fn g007a9d10_m_FUN_007a9d10_0(env: &mut Env, this_: u32, a: i32, b: i32, f: f32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = a;
    env.set_fix::<i32>(env.fix::<u32>(this_ + 4) + 0, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = b;
    env.set_fix::<i32>(((this_ + 8) + ((a as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = f;
    env.set_fix::<f32>(((this_ + 184) + ((a as u32) * 4)), __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
