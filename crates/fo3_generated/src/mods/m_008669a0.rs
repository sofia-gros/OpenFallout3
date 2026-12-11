pub fn g008669a0_m_GetNext_1(env: &mut Env, mut node: u32) -> u32 {
    let mut light: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return light;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(env.fix::<u32>(node) + 0);
    node = __t1;
    __pc = 1;
    }
    3 => {
    light = env.fix::<u32>(env.fix::<u32>(node) + 4);
    __pc = 2;
    }
    4 => {
    return (0 as u32);
    __pc = 3;
    }
    5 => {
    __pc = if (!(node != PTR_NULL)) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g008669a0_fn_0(env: &mut Env, lights: u32, type_: u32, wanted: u32) -> u32 {
    let mut result: u32 = 0;
    let mut pNode: u32 = 0;
    let mut count: u32 = 0;
    let mut light: u32 = 0;
    let mut enabled: u8 = 0;
    let mut special: u32 = 0;
    let mut match_: u8 = 0;
    let mut found: u32 = 0;
    let mut __pc: u32 = 42;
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
    __pc = 1;
    }
    3 => {
    let __t1 = (0 as u32);
    result = __t1;
    __pc = 2;
    }
    4 => {
    __pc = if ((result != PTR_NULL) && (!(env.fix::<u8>(result + 156) != 0))) { 3 } else { 2 };
    }
    5 => {
    let __t2 = env.fix::<u32>(lights + 28);
    result = __t2;
    __pc = 4;
    }
    6 => {
    __pc = 1;
    }
    7 => {
    __pc = if (pNode != PTR_NULL) { 12 } else { 6 };
    }
    8 => {
    __pc = 6;
    }
    9 => {
    let __t3 = light;
    result = __t3;
    __pc = 8;
    }
    10 => {
    let __t4 = found;
    found = ((__t4) + 1);
    __pc = if (((light != PTR_NULL) && (env.fix::<u8>(light + 156) != 0)) && ((__t4 as u32) == (wanted as u32))) { 9 } else { 7 };
    }
    11 => {
    let __t5 = env.fix::<u32>(pNode + 0);
    pNode = __t5;
    __pc = 10;
    }
    12 => {
    light = env.fix::<u32>(pNode + 4);
    __pc = 11;
    }
    13 => {
    found = (0 as u32);
    __pc = 7;
    }
    14 => {
    pNode = env.fix::<u32>(lights + 16);
    __pc = 13;
    }
    15 => {
    __pc = 1;
    }
    16 => {
    __pc = if (pNode != PTR_NULL) { 21 } else { 15 };
    }
    17 => {
    __pc = 15;
    }
    18 => {
    let __t6 = light;
    result = __t6;
    __pc = 17;
    }
    19 => {
    let __t7 = found;
    found = ((__t7) + 1);
    __pc = if (((light != PTR_NULL) && (env.fix::<u8>(light + 156) != 0)) && ((__t7 as u32) == (wanted as u32))) { 18 } else { 16 };
    }
    20 => {
    let __t8 = env.fix::<u32>(pNode + 0);
    pNode = __t8;
    __pc = 19;
    }
    21 => {
    light = env.fix::<u32>(pNode + 4);
    __pc = 20;
    }
    22 => {
    found = (0 as u32);
    __pc = 16;
    }
    23 => {
    pNode = env.fix::<u32>(lights + 20);
    __pc = 22;
    }
    24 => {
    __pc = 1;
    }
    25 => {
    let __t9 = (0 as u32);
    result = __t9;
    __pc = 24;
    }
    26 => {
    __pc = if ((result != PTR_NULL) && (!(env.fix::<u8>(result + 156) != 0))) { 25 } else { 24 };
    }
    27 => {
    let __t10 = env.fix::<u32>(lights + 24);
    result = __t10;
    __pc = 26;
    }
    28 => {
    __pc = 1;
    }
    29 => {
    __pc = if (pNode != PTR_NULL) { 37 } else { 28 };
    }
    30 => {
    __pc = 28;
    }
    31 => {
    let __t11 = light;
    result = __t11;
    __pc = 30;
    }
    32 => {
    let __t12 = count;
    count = ((__t12) + 1);
    __pc = if ((__t12 as u32) == (wanted as u32)) { 31 } else { 29 };
    }
    33 => {
    __pc = if ((match_ != 0) && (enabled != 0)) { 32 } else { 29 };
    }
    34 => {
    match_ = (((((env.fix::<u8>(light + 157) as u32) == (type_ as u32)) as i32) ^ ((special as u8) as i32)) as u8);
    __pc = 33;
    }
    35 => {
    special = (if (((env.fix::<u8>(light + 157) as u32) > (type_ as u32)) && ((type_ as u32) == (1 as u32))) { type_ } else { (0 as u32) });
    __pc = 34;
    }
    36 => {
    enabled = env.fix::<u8>(light + 156);
    __pc = 35;
    }
    37 => {
    light = g008669a0_m_GetNext_1(env, pNode);
    __pc = 36;
    }
    38 => {
    count = (0 as u32);
    __pc = 29;
    }
    39 => {
    pNode = env.fix::<u32>(lights + 12);
    __pc = 38;
    }
    40 => {
    let __sw: i64 = ((type_ as i64) as i64);
    __pc = if __sw == ((1 as i64) as i64) { 39 } else if __sw == ((2 as i64) as i64) { 39 } else if __sw == ((3 as i64) as i64) { 39 } else if __sw == ((4 as i64) as i64) { 39 } else if __sw == ((5 as i64) as i64) { 27 } else if __sw == ((6 as i64) as i64) { 23 } else if __sw == ((7 as i64) as i64) { 14 } else if __sw == ((8 as i64) as i64) { 5 } else { 1 };
    }
    41 => {
    __pc = if (lights != PTR_NULL) { 40 } else { 1 };
    }
    42 => {
    result = (0 as u32);
    __pc = 41;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
