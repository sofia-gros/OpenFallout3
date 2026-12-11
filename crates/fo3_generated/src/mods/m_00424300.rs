pub fn g00424300_fn_0(env: &mut Env) -> bool {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    __pc = if (env.g::<bool>(41) || env.g::<bool>(42)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
