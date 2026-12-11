pub fn g00bb3220_m_GetEntryValue_0(env: &mut Env, this_: u32) -> u32 {
    let mut entry: u32 = 0;
    let mut __pc: u32 = 4;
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
    return env.fix::<u32>((env.ptr_add((entry as u32), (8 as i64)) as u32));
    __pc = 1;
    }
    3 => {
    __pc = if (entry != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    entry = env.fix::<u32>((env.ptr_add((this_ as u32), (260 as i64)) as u32));
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
