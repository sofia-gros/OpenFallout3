pub fn g0076fed0_fn_0(env: &mut Env, pThis: u32, iUnused: i32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>(pThis + 416);
    __pc = 0;
    }
    2 => {
    return env.fix::<i32>(pThis + 1512);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<i8>(pThis + 1449) as i32) == (0 as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
