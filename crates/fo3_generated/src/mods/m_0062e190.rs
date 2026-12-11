pub fn g0062e190_m_FUN_0062e190_0(env: &mut Env, this_: u32, a: i32, b: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = b;
    env.set_fix::<i32>(((this_ + 40) + ((a as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (((a as i32) >= (1 as i32)) && ((a as i32) <= (18 as i32))) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
