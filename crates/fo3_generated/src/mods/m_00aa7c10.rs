pub fn g00aa7c10_m_GetPackedZeroFlags_0(env: &mut Env, this_: u32) -> u32 {
    let mut fieldBytes: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((((((((((((env.fix::<u8>(fieldBytes + ((233 as u32) * 1)) as i32) == (0 as i32)) as i32) * (2 as i32)) as i32) | (((env.fix::<u8>(fieldBytes + ((232 as u32) * 1)) as i32) == (0 as i32)) as i32)) as i32) * (2 as i32)) as i32) | (((env.fix::<u8>(fieldBytes + ((231 as u32) * 1)) as i32) == (0 as i32)) as i32)) as i32) * (2 as i32)) as i32) | (((env.fix::<u8>(fieldBytes + ((230 as u32) * 1)) as i32) == (0 as i32)) as i32)) as u32);
    __pc = 0;
    }
    2 => {
    fieldBytes = (this_ as u32);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}
