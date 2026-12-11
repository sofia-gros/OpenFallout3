pub fn g00600a40_m_FUN_00600a40_0(env: &mut Env, this_: u32, words: u32, newValue: f32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = newValue;
    env.set_fix::<f32>(this_ + 120, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<u32>(words + 8);
    env.set_fix::<u32>(this_ + 132, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<u32>(words + 4);
    env.set_fix::<u32>(this_ + 128, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<u32>(words + 0);
    env.set_fix::<u32>(this_ + 124, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
