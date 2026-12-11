pub fn g00c45ab0_fn_0(env: &mut Env) -> bool {
    let mut __pc: u32 = 3;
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
    __pc = if (env.g::<u16>(7) != 0) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
