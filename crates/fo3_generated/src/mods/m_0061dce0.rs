pub fn g0061dce0_m_FUN_0061dce0_0(env: &mut Env, this_: u32, index: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (((index as u32) <= (28 as u32)) && (((env.fix::<u32>((this_ + 0) + ((index as u32) * 4)) as u32) & (2 as u32)) != 0)) { 1 } else { 0 });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
