pub fn g00bea720_fn_0(env: &mut Env, a: u32, b: u32) -> i32 {
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((x as i32) > (y as i32))) as i32);
    __pc = 0;
    }
    2 => {
    return (-1);
    __pc = 1;
    }
    3 => {
    __pc = if ((x as i32) < (y as i32)) { 2 } else { 1 };
    }
    4 => {
    y = env.fix::<i32>(env.fix::<u32>((b as u32)));
    __pc = 3;
    }
    5 => {
    x = env.fix::<i32>(env.fix::<u32>((a as u32)));
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0;
}
