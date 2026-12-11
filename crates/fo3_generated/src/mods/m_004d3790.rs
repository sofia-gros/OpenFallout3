pub fn g004d3790_m_FUN_004d3790_0(env: &mut Env, this_: u32, value: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<i32>(this_ + 192, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((((env.fix::<u8>(this_ + 36) as i32) & (1 as i32)) as i32) == (0 as i32)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
