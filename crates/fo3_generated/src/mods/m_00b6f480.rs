pub fn g00b6f480_m_FUN_00b6f480_0(env: &mut Env, this_: u32, a: i32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (if ((a as i32) != (3 as i32)) { 3 } else { 0 });
    env.set_fix::<i32>(this_ + 108, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
