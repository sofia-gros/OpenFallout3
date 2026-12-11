pub fn g007522d0_fn_0(env: &mut Env, procedure: i32) -> bool {
    let mut value: i32 = 0;
    let mut __pc: u32 = 4;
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
    __pc = 0;
    }
    3 => {
    __pc = if (((value as i32) < (2 as i32)) || ((value as i32) > (3 as i32))) { 1 } else { 2 };
    }
    4 => {
    value = procedure;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
