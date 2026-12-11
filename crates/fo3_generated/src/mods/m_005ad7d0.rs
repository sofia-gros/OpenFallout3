pub fn g005ad7d0_m_FUN_005ad7d0_0(env: &mut Env, this_: u32, other: u32) -> u8 {
    let mut second: u8 = 0;
    let mut first: u8 = 0;
    let mut firstValue: i32 = 0;
    let mut secondValue: i32 = 0;
    let mut __pc: u32 = 37;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u8);
    __pc = 0;
    }
    2 => {
    return (1 as u8);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<f32>(this_ + 12) as f64) != (env.fix::<f32>(other + 12) as f64)) { 2 } else { 1 };
    }
    4 => {
    return (1 as u8);
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<i32>(this_ + 8) as i32) != (env.fix::<i32>(other + 8) as i32)) { 4 } else { 3 };
    }
    6 => {
    return (1 as u8);
    __pc = 5;
    }
    7 => {
    __pc = if ((firstValue as i32) != (secondValue as i32)) { 6 } else { 5 };
    }
    8 => {
    let __t1 = env.fix::<i32>(other + 4);
    secondValue = __t1;
    __pc = 7;
    }
    9 => {
    let __t2 = 0;
    secondValue = __t2;
    __pc = 7;
    }
    10 => {
    __pc = if ((second as i32) == (2 as i32)) { 8 } else { 9 };
    }
    11 => {
    let __t3 = env.fix::<i32>(this_ + 4);
    firstValue = __t3;
    __pc = 10;
    }
    12 => {
    let __t4 = 0;
    firstValue = __t4;
    __pc = 10;
    }
    13 => {
    __pc = if ((first as i32) == (2 as i32)) { 11 } else { 12 };
    }
    14 => {
    return (1 as u8);
    __pc = 13;
    }
    15 => {
    __pc = if ((firstValue as i32) != (secondValue as i32)) { 14 } else { 13 };
    }
    16 => {
    let __t5 = env.fix::<i32>(other + 4);
    secondValue = __t5;
    __pc = 15;
    }
    17 => {
    let __t6 = 0;
    secondValue = __t6;
    __pc = 15;
    }
    18 => {
    __pc = if ((second as i32) == (1 as i32)) { 16 } else { 17 };
    }
    19 => {
    let __t7 = env.fix::<i32>(this_ + 4);
    firstValue = __t7;
    __pc = 18;
    }
    20 => {
    let __t8 = 0;
    firstValue = __t8;
    __pc = 18;
    }
    21 => {
    __pc = if ((first as i32) == (1 as i32)) { 19 } else { 20 };
    }
    22 => {
    return (1 as u8);
    __pc = 21;
    }
    23 => {
    __pc = if ((firstValue as i32) != (secondValue as i32)) { 22 } else { 21 };
    }
    24 => {
    let __t9 = env.fix::<i32>(other + 4);
    secondValue = __t9;
    __pc = 23;
    }
    25 => {
    let __t10 = 0;
    secondValue = __t10;
    __pc = 23;
    }
    26 => {
    __pc = if ((second as i32) == (0 as i32)) { 24 } else { 25 };
    }
    27 => {
    let __t11 = env.fix::<i32>(this_ + 4);
    firstValue = __t11;
    __pc = 26;
    }
    28 => {
    let __t12 = 0;
    firstValue = __t12;
    __pc = 26;
    }
    29 => {
    __pc = if ((first as i32) == (0 as i32)) { 27 } else { 28 };
    }
    30 => {
    __pc = 29;
    }
    31 => {
    __pc = 30;
    }
    32 => {
    return (1 as u8);
    __pc = 31;
    }
    33 => {
    __pc = if ((first as u8) != (second as u8)) { 32 } else { 31 };
    }
    34 => {
    first = env.fix::<u8>(this_ + 0);
    __pc = 33;
    }
    35 => {
    second = env.fix::<u8>(other + 0);
    __pc = 34;
    }
    36 => {
    return (1 as u8);
    __pc = 35;
    }
    37 => {
    __pc = if (other == 0) { 36 } else { 35 };
    }
    _ => { break; }
    }
    }
    return 0;
}
