pub fn g0043bd10_m_FUN_0043bd10_0(env: &mut Env, this_: u32, index: i32) -> u32 {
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
    return env.fix::<u32>((this_ + 424) + ((index as u32) * 4));
    __pc = 1;
    }
    3 => {
    __pc = if (((index as i32) >= (0 as i32)) && (((index as u32) as u32) <= (254 as u32))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
