pub fn g006db490_m_FUN_006db490_0(env: &mut Env, this_: u32, output: u32, count: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.ptr_add(env.fix::<u32>(this_ + 20), (count as i64));
    env.set_fix::<u32>(this_ + 20, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
