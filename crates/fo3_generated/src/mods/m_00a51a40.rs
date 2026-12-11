pub fn g00a51a40_m_SetValueIfFlagClear_0(env: &mut Env, this_: u32, value: u32, flag: u16) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<u32>(this_ + 44, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((flag as i32) == (0 as i32)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
