pub fn g006b1b60_m_FUN_006b1b60_0(env: &mut Env, this_: u32, arg0: i32, source: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i32>(source + 60);
    env.set_fix::<i32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (source != PTR_NULL) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
