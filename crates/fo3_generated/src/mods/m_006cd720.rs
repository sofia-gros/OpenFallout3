pub fn g006cd720_fn_0(env: &mut Env, input: u32, output: u32, type_: u32) -> u32 {
    let mut __pc: u32 = 8;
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
    return (4 as u32);
    __pc = 1;
    }
    3 => {
    let __t1 = env.fix::<u32>((input as u32));
    env.set_fix::<u32>(output, __t1);
    __pc = 2;
    }
    4 => {
    return (2 as u32);
    __pc = 3;
    }
    5 => {
    let __t2 = (env.fix::<u16>((input as u32)) as u32);
    env.set_fix::<u32>(output, __t2);
    __pc = 4;
    }
    6 => {
    return (1 as u32);
    __pc = 5;
    }
    7 => {
    let __t3 = (env.fix::<u8>((input as u32)) as u32);
    env.set_fix::<u32>(output, __t3);
    __pc = 6;
    }
    8 => {
    let __sw: i64 = ((type_ as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 7 } else if __sw == ((1 as i64) as i64) { 5 } else if __sw == ((2 as i64) as i64) { 3 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
