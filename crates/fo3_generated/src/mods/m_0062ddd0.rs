pub fn g0062ddd0_m_FUN_0062ddd0_0(env: &mut Env, this_: u32, index: u32, value: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<u32>(((this_ + 40) + ((index as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((index as u32) <= (2 as u32)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
