pub fn g00b665c0_fn_2(env: &mut Env, unk00: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00b665c0_fn_1(env: &mut Env, p: u32) -> bool {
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
    __pc = if g00b665c0_fn_2(env, p) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00b665c0_fn_0(env: &mut Env, a: i32) -> i8 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as i8);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}
