pub fn g006139f0_m_FUN_006139f0_0(env: &mut Env, this_: u32, value: f32) -> () {
    let mut current: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (value != 0.0);
    env.set_fix::<bool>(current + 221, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (current != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    current = env.fix::<u32>(this_ + 44);
    __pc = 2;
    }
    4 => {
    __pc = if (env.fix::<i32>(this_ + 4) != 0) { 3 } else { 0 };
    }
    _ => { break; }
    }
    }
}
