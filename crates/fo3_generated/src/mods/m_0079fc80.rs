pub fn g0079fc80_m_FUN_0079fc80_0(env: &mut Env, this_: u32, i: i32, v: i32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = v;
    env.set_fix::<i32>((env.fix::<u32>(this_ + 28) + ((i as u32) * 20)) + 4, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
