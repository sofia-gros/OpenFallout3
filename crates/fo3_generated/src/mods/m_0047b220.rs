pub fn g0047b220_m_FUN_0047b220_0(env: &mut Env, this_: u32, row: u32, column: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return (env.fix::<u32>(this_ + 16) + ((((((env.fix::<u32>(this_ + 12) as u32) * (row as u32)) as u32) + (column as u32)) as u32) * 4));
    __pc = 1;
    }
    3 => {
    __pc = if (((row as u32) < (env.fix::<u32>(this_ + 12) as u32)) && ((column as u32) < (env.fix::<u32>(this_ + 12) as u32))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
