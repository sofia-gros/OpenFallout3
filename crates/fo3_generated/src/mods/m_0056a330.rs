pub fn g0056a330_m_FUN_0056a330_0(env: &mut Env, this_: u32) -> i32 {
    let mut type_: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if (((type_ as u32) == (8 as u32)) || ((type_ as u32) == (29 as u32))) { 2 } else { 1 };
    }
    4 => {
    type_ = ((env.fix::<u32>(this_ + 0) as u32) & (127 as u32));
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
