pub fn g00ba2a00_m_FUN_00ba2a00_0(env: &mut Env, this_: u32, index: u16) -> u32 {
    let mut i: i16 = 0;
    let mut __pc: u32 = 2;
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
    i = (index as i16);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
