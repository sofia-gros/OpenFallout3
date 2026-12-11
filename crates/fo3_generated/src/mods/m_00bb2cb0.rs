pub fn g00bb2cb0_m_FUN_00bb2cb0_0(env: &mut Env, this_: u32) -> () {
    let mut i: i32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (env.fix::<u16>(this_ + 40) as i32)) { 3 } else { 0 };
    }
    3 => {
    let __t1 = (0 as u8);
    env.set_fix::<u8>((env.fix::<u32>(this_ + 44) + ((i as u32) * 68)) + 60, __t1);
    __pc = 1;
    }
    4 => {
    i = 0;
    __pc = 2;
    }
    5 => {
    __pc = if (env.fix::<u32>(this_ + 44) != PTR_NULL) { 4 } else { 0 };
    }
    _ => { break; }
    }
    }
}
