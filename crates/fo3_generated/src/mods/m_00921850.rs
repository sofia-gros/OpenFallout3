pub fn g00921850_fn_0(env: &mut Env, a: u8, b: u8, c: u8, d: u8) -> u32 {
    let mut result: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = ((((result as u32) << ((8) as u32)) as u32) + (c as u32));
    result = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = ((((result as u32) << ((8) as u32)) as u32) + (b as u32));
    result = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = ((((result as u32) << ((8) as u32)) as u32) + (a as u32));
    result = __t3;
    __pc = 3;
    }
    5 => {
    result = (d as u32);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0;
}
