pub fn g00726830_m_FUN_00726830_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(env.fix::<u32>(this_ + 128) + 40, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (env.fix::<u32>(this_ + 128) != PTR_NULL) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
