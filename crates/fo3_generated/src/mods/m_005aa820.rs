pub fn g005aa820_m_FUN_005aa820_0(env: &mut Env, this_: u32, src: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i32>(src);
    env.set_fix::<i32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 4, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
