pub fn g004e69f0_m_FUN_004e69f0_0(env: &mut Env, this_: u32, set: bool) -> () {
    let mut value: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((value as u32) | (256 as u32));
    env.set_fix::<u32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((value as u32) & ((!256) as u32));
    env.set_fix::<u32>(this_ + 8, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if set { 1 } else { 2 };
    }
    4 => {
    value = env.fix::<u32>(this_ + 8);
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<u8>(env.fix::<u32>(this_ + 28) + 4) as i32) != (28 as i32)) { 4 } else { 0 };
    }
    _ => { break; }
    }
    }
}
