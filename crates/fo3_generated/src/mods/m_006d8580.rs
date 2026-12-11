pub fn g006d8580_fn_0(env: &mut Env, form: u32, flags: u32) -> i16 {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as i16);
    __pc = 0;
    }
    2 => {
    __pc = if ((form as u32) != PTR_NULL) { 1 } else { 1 };
    }
    3 => {
    return (28 as i16);
    __pc = 1;
    }
    4 => {
    __pc = if (((flags as u32) & (6 as u32)) != 0) { 3 } else { 1 };
    }
    5 => {
    __pc = if (!((form as u32) != PTR_NULL)) { 2 } else { 4 };
    }
    _ => { break; }
    }
    }
    return 0;
}
