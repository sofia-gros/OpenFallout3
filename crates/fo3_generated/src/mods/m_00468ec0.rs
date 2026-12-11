pub fn g00468ec0_m_FUN_00468ec0_0(env: &mut Env, this_: u32, index: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<u32>((this_ + 32) + ((((index as u32) >> ((5) as u32)) as u32) * 4)) as u32) & (((1 as u32) << ((((index as u32) & (1 as u32))) as u32)) as u32)) as u32) > (0 as u32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}
