pub fn g006d6d90_m_FUN_006d6d90_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.cell::<u32>(81, ((((env.fix::<u8>(this_ + 0) as i32) & (3 as i32)) as u32) * 4) as usize) as u32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
