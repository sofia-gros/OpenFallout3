pub fn g00630c90_m_FUN_00630c90_0(env: &mut Env, this_: u32, a1: u32, a2: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = a2;
    env.set_fix::<i32>(((this_ + 40) + ((a1 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((a1 as u32) <= (7 as u32)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
