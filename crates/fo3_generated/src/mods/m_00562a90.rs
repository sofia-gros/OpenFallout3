pub fn g00562a90_fn_0(env: &mut Env, input: u32) -> u32 {
    let mut result: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return env.fix::<u32>(result + 4);
    __pc = 1;
    }
    3 => {
    __pc = if (result != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    result = (input as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
