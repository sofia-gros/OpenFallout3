pub fn g00aa2480_m_FUN_00aa2480_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 204, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.fix::<u32>(this_ + 48) as u32) | (2048 as u32));
    env.set_fix::<u32>(this_ + 48, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
