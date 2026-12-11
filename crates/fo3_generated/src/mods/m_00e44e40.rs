pub fn g00e44e40_m_FindFirstUnflaggedObject_0(env: &mut Env, this_: u32) -> u32 {
    let mut i: i32 = 0;
    let mut object: u32 = 0;
    let mut __pc: u32 = 7;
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
    __pc = if ((i as i32) < (env.fix::<i32>(this_ + 48) as i32)) { 6 } else { 1 };
    }
    3 => {
    i = ((i) + 1);
    __pc = 2;
    }
    4 => {
    return object;
    __pc = 3;
    }
    5 => {
    __pc = if ((((env.fix::<u8>(object + 12) as i32) & (1 as i32)) as i32) == (0 as i32)) { 4 } else { 3 };
    }
    6 => {
    object = env.fix::<u32>(env.fix::<u32>(this_ + 44) + ((i as u32) * 4));
    __pc = 5;
    }
    7 => {
    i = 0;
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
