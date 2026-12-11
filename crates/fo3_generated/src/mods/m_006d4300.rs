pub fn g006d4300_fn_0(env: &mut Env, a: u32, b: u32) -> i32 {
    let mut loA: u32 = 0;
    let mut hiA: u32 = 0;
    let mut loB: u32 = 0;
    let mut hiB: u32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((loA as u32) < (loB as u32))) as i32);
    __pc = 0;
    }
    2 => {
    return (-1);
    __pc = 1;
    }
    3 => {
    __pc = if ((loA as u32) > (loB as u32)) { 2 } else { 1 };
    }
    4 => {
    return 1;
    __pc = 3;
    }
    5 => {
    __pc = if ((hiA as u32) < (hiB as u32)) { 4 } else { 3 };
    }
    6 => {
    return (-1);
    __pc = 5;
    }
    7 => {
    __pc = if ((hiA as u32) > (hiB as u32)) { 6 } else { 5 };
    }
    8 => {
    hiB = env.fix::<u32>(b + 48);
    __pc = 7;
    }
    9 => {
    loB = env.fix::<u32>(b + 44);
    __pc = 8;
    }
    10 => {
    hiA = env.fix::<u32>(a + 48);
    __pc = 9;
    }
    11 => {
    loA = env.fix::<u32>(a + 44);
    __pc = 10;
    }
    _ => { break; }
    }
    }
    return 0;
}
