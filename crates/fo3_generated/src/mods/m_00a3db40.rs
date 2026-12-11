pub fn g00a3db40_m_FUN_00a3db40_0(env: &mut Env, this_: u32, aiSlot: i16) -> i32 {
    let mut p: u32 = 0;
    let mut __pc: u32 = 9;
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
    return env.fix::<i32>(env.ptr_add(p, (((3 as i64)) * 4)));
    __pc = 1;
    }
    3 => {
    __pc = if (p != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    p = env.fix::<u32>((env.ptr_add(this_, (24 as i64)) as u32));
    __pc = 3;
    }
    5 => {
    return env.fix::<i32>(env.ptr_add(p, (((3 as i64)) * 4)));
    __pc = 1;
    }
    6 => {
    __pc = if (p != PTR_NULL) { 5 } else { 1 };
    }
    7 => {
    p = env.fix::<u32>((env.ptr_add(this_, (28 as i64)) as u32));
    __pc = 6;
    }
    8 => {
    __pc = if ((aiSlot as i32) == (1 as i32)) { 7 } else { 1 };
    }
    9 => {
    __pc = if ((aiSlot as i32) == (0 as i32)) { 4 } else { 8 };
    }
    _ => { break; }
    }
    }
    return 0;
}
