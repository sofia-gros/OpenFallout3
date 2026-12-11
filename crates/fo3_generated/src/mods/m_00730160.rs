pub fn g00730160_m_FUN_00730160_0(env: &mut Env, this_: u32, p: u32) -> bool {
    let mut index: i32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    return false;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.cell::<u8>(94, ((((((index as i32) * (8 as i32)) as i32) + (6 as i32)) as u32) * 1) as usize) as i32) == (0 as i32)) { 2 } else { 1 };
    }
    4 => {
    index = env.fix::<i32>((env.ptr_add((this_ as u32), (976 as i64)) as u32));
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<u8>(p + ((248 as u32) * 1)) as i32) != (0 as i32)) { 4 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
