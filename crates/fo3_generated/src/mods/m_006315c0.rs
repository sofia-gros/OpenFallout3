pub fn g006315c0_m_FUN_006315c0_0(env: &mut Env, this_: u32, index: u32, value: u32) -> () {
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
    __pc = if ((((index as u32) - (1 as u32)) as u32) <= (28 as u32)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
