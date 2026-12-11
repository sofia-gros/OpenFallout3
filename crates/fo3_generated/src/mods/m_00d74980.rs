pub fn g00d74980_m_FindMappedValue_0(env: &mut Env, this_: u32, value: i32) -> i32 {
    let mut i: i32 = 0;
    let mut __pc: u32 = 6;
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
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (env.fix::<i32>(this_ + 4) as i32)) { 5 } else { 1 };
    }
    4 => {
    return env.fix::<i32>(env.fix::<u32>(this_ + 0) + ((((((i as i32) * (3 as i32)) as i32) + (2 as i32)) as u32) * 4));
    __pc = 2;
    }
    5 => {
    __pc = if (((env.fix::<i32>(env.fix::<u32>(this_ + 0) + ((((i as i32) * (3 as i32)) as u32) * 4)) as i32) == (value as i32)) || ((env.fix::<i32>(env.fix::<u32>(this_ + 0) + ((((((i as i32) * (3 as i32)) as i32) + (1 as i32)) as u32) * 4)) as i32) == (value as i32))) { 4 } else { 2 };
    }
    6 => {
    i = 0;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
