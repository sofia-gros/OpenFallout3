pub fn g00d5e2e0_m_GetNextKey_0(env: &mut Env, this_: u32, mut key: i32) -> i32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return key;
    __pc = 0;
    }
    2 => {
    let __t1 = (-1);
    key = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((key as i32) >= (env.fix::<i32>((env.ptr_add((this_ as u32), (52 as i64)) as u32)) as i32)) { 2 } else { 1 };
    }
    4 => {
    key = ((key) + 1);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
