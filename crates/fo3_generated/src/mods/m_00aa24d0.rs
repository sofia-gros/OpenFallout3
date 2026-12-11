pub fn g00aa24d0_m_FUN_00aa24d0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u8);
    env.set_fix::<u8>(this_ + 268, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u8);
    env.set_fix::<u8>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.g::<i32>(25) as u32);
    env.set_fix::<u32>(this_ + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
