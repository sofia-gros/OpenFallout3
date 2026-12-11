pub fn g00aad3a0_m_FUN_00aad3a0_0(env: &mut Env, this_: u32, value: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<i32>(this_ + 144, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<i32>(this_ + 188);
    env.set_fix::<i32>(this_ + 188, ((__t2) + 1));
    let __t3 = env.fix::<i32>(this_ + 144);
    env.set_fix::<i32>(((this_ + 148) + ((__t2 as u32) * 4)), __t3);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
