pub fn g00e3df60_m_FindByTypeAndOccurrence_0(env: &mut Env, this_: u32, type_: i32, occurrence: i32) -> u32 {
    let mut matched: i32 = 0;
    let mut index: i32 = 0;
    let mut __pc: u32 = 9;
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
    index = ((index) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((index as i32) < (env.fix::<i32>(this_ + 4) as i32)) { 7 } else { 1 };
    }
    4 => {
    matched = ((matched) + 1);
    __pc = 2;
    }
    5 => {
    return (env.fix::<u32>(this_ + 0) + ((index as u32) * 12));
    __pc = 4;
    }
    6 => {
    __pc = if ((matched as i32) == (occurrence as i32)) { 5 } else { 4 };
    }
    7 => {
    __pc = if ((env.fix::<i16>((env.fix::<u32>(this_ + 0) + ((index as u32) * 12)) + 6) as i16) == ((type_ as i16) as i16)) { 6 } else { 2 };
    }
    8 => {
    index = 0;
    __pc = 3;
    }
    9 => {
    matched = 0;
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
