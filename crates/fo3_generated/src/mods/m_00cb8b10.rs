pub fn g00cb8b10_m_FUN_00cb8b10_0(env: &mut Env, this_: u32, apUnused: u32, a2: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 80;
    env.set_fix::<i32>((a2 + ((0 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 8;
    env.set_fix::<i32>((a2 + ((1 as u32) * 4)), __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
