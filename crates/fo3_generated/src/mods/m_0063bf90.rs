pub fn g0063bf90_m_FUN_0063bf90_0(env: &mut Env, this_: u32, index: i32, value: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<i32>(this_ + 40, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((index as i32) == (1 as i32)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
