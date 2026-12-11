pub fn g00866530_fn_0(env: &mut Env, format: u32, components: u32, bytes: u32) -> u32 {
    let mut __pc: u32 = 13;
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
    return (8 as u32);
    __pc = 1;
    }
    3 => {
    let __t1 = (12 as u32);
    env.set_fix::<u32>(bytes, __t1);
    __pc = 2;
    }
    4 => {
    let __t2 = (3 as u32);
    env.set_fix::<u32>(components, __t2);
    __pc = 3;
    }
    5 => {
    return (9 as u32);
    __pc = 4;
    }
    6 => {
    let __t3 = (16 as u32);
    env.set_fix::<u32>(bytes, __t3);
    __pc = 5;
    }
    7 => {
    let __t4 = (4 as u32);
    env.set_fix::<u32>(components, __t4);
    __pc = 6;
    }
    8 => {
    return (7 as u32);
    __pc = 7;
    }
    9 => {
    return (4 as u32);
    __pc = 8;
    }
    10 => {
    let __t5 = (1 as u32);
    env.set_fix::<u32>(bytes, __t5);
    __pc = 9;
    }
    11 => {
    let __sw: i64 = ((format as i64) as i64);
    __pc = if __sw == ((1 as i64) as i64) { 10 } else if __sw == ((22 as i64) as i64) { 10 } else if __sw == ((2 as i64) as i64) { 8 } else if __sw == ((3 as i64) as i64) { 8 } else if __sw == ((4 as i64) as i64) { 8 } else if __sw == ((5 as i64) as i64) { 8 } else if __sw == ((6 as i64) as i64) { 8 } else if __sw == ((7 as i64) as i64) { 8 } else if __sw == ((8 as i64) as i64) { 8 } else if __sw == ((9 as i64) as i64) { 8 } else if __sw == ((10 as i64) as i64) { 8 } else if __sw == ((11 as i64) as i64) { 8 } else if __sw == ((14 as i64) as i64) { 8 } else if __sw == ((15 as i64) as i64) { 8 } else if __sw == ((18 as i64) as i64) { 8 } else if __sw == ((19 as i64) as i64) { 8 } else if __sw == ((20 as i64) as i64) { 8 } else if __sw == ((21 as i64) as i64) { 8 } else if __sw == ((12 as i64) as i64) { 7 } else if __sw == ((13 as i64) as i64) { 7 } else if __sw == ((23 as i64) as i64) { 7 } else if __sw == ((24 as i64) as i64) { 7 } else if __sw == ((16 as i64) as i64) { 4 } else if __sw == ((17 as i64) as i64) { 4 } else { 1 };
    }
    12 => {
    let __t6 = (4 as u32);
    env.set_fix::<u32>(bytes, __t6);
    __pc = 11;
    }
    13 => {
    let __t7 = (1 as u32);
    env.set_fix::<u32>(components, __t7);
    __pc = 12;
    }
    _ => { break; }
    }
    }
    return 0;
}
