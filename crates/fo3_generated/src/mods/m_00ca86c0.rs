pub fn g00ca86c0_m_FUN_00ca86c0_0(env: &mut Env, this_: u32) -> u8 {
    let mut kind: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u8);
    __pc = 0;
    }
    2 => {
    return (1 as u8);
    __pc = 1;
    }
    3 => {
    __pc = if (((kind as u32) == (4 as u32)) || ((kind as u32) == (3 as u32))) { 2 } else { 1 };
    }
    4 => {
    kind = env.fix::<u32>((env.ptr_add((this_ as u32), (8 as i64)) as u32));
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
