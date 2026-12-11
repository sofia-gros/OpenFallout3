pub fn g005aaae0_m_FUN_005aaae0_0(env: &mut Env, this_: u32, a2: f32) -> u32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (this_ as u32);
    __pc = 0;
    }
    2 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 4, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (14674520 as u32);
    env.set_fix::<u32>(this_ + 0, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = a2;
    env.set_fix::<f32>(this_ + 8, __t3);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
