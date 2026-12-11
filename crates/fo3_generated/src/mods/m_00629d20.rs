pub fn g00629d20_fn_0(env: &mut Env, item: u32) -> i32 {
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
    __pc = if ((item != PTR_NULL) && ((env.fix::<u8>(env.fix::<u32>(item + 8) + 4) as i32) == (40 as i32))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
