pub fn g00e49100_m_GetNextKey_0(env: &mut Env, this_: u32, key: i32) -> i32 {
    let mut shape: u32 = 0;
    let mut iMaxKey: i32 = 0;
    let mut iNextKey: i32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return iNextKey;
    __pc = 0;
    }
    2 => {
    let __t1 = (-1);
    iNextKey = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((iNextKey as i32) >= (iMaxKey as i32)) { 2 } else { 1 };
    }
    4 => {
    iNextKey = ((key as i32) + (1 as i32));
    __pc = 3;
    }
    5 => {
    iMaxKey = ((env.fix::<i32>((env.ptr_add((shape as u32), (36 as i64)) as u32)) as i32) + (env.fix::<i32>((env.ptr_add((shape as u32), (24 as i64)) as u32)) as i32));
    __pc = 4;
    }
    6 => {
    shape = env.fix::<u32>((env.ptr_add((this_ as u32), (8 as i64)) as u32));
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}
