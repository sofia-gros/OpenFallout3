pub fn g00be8ad0_m_FUN_00be8ad0_0(env: &mut Env, this_: u32, index: i32) -> u32 {
    let mut word: u16 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((word as u32) as u32) << ((8) as u32)) as u32) | (env.fix::<u8>((this_ as u32) + ((((index as i32) + (7144 as i32)) as u32) * 1)) as u32));
    __pc = 0;
    }
    2 => {
    word = ((((((env.fix::<u8>((this_ as u32) + ((((index as i32) + (7060 as i32)) as u32) * 1)) as i32) << ((8) as u32)) as u16) as i32) | (env.fix::<u8>((this_ as u32) + ((((index as i32) + (7088 as i32)) as u32) * 1)) as i32)) as u16);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}
