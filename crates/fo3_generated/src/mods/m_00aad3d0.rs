pub fn g00aad3d0_m_FUN_00aad3d0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.fix::<i32>((this_ + 148) + ((env.fix::<i32>(this_ + 188) as u32) * 4)) as u32);
    env.set_fix::<u32>(this_ + 144, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<i32>(this_ + 188);
    env.set_fix::<i32>(this_ + 188, ((__t2) - 1));
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
