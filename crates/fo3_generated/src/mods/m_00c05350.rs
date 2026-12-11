pub fn g00c05350_m_FUN_00c05350_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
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
    __pc = if ((env.g::<i8>(5) != 0) && (env.fix::<i32>((env.ptr_add((this_ as u32), (88 as i64)) as u32)) != 0)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
