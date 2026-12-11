pub fn g005ad560_m_FUN_005ad560_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>(this_ + 4);
    __pc = 0;
    }
    2 => {
    let __t1 = (((env.fix::<i32>(this_ + 4) as u32)).swap_bytes() as i32);
    env.set_fix::<i32>(this_ + 4, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}
