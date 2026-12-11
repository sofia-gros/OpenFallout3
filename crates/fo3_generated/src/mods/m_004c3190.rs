pub fn g004c3190_m_FUN_004c3190_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<u8>(((this_ + 80) + ((5 as u32) * 1))) as i32) | (3 as i32)) as u8);
    env.set_fix::<u8>(((this_ + 80) + ((5 as u32) * 1)), __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t2 = (54 as u8);
    env.set_fix::<u8>(this_ + 4, __t2);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
