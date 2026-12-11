pub fn g007561b0_m_FUN_007561b0_0(env: &mut Env, this_: u32, aeLimb: i32, apNode: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 540, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((aeLimb as i32) == (0 as i32)) { 1 } else { 0 };
    }
    3 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 536, __t2);
    __pc = 2;
    }
    4 => {
    __pc = if ((aeLimb as i32) == (1 as i32)) { 3 } else { 2 };
    }
    5 => {
    let __t3 = apNode;
    env.set_fix::<u32>(((this_ + 476) + ((aeLimb as u32) * 4)), __t3);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
