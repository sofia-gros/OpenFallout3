pub fn g00d51760_fn_0(env: &mut Env, buf: u32, stats: u32) -> () {
    let mut p: u32 = 0;
    let mut end: u32 = 0;
    let mut __pc: u32 = 66;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if (env.ptr_key(p) < env.ptr_key(end)) { 64 } else { 0 };
    }
    2 => {
    let __t1 = p;
    p = env.ptr_add(__t1, 4);
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    let __t2 = p;
    p = env.ptr_add(__t2, 4);
    __pc = 3;
    }
    5 => {
    __pc = 2;
    }
    6 => {
    let __t3 = ((env.fix::<i32>(stats + 12) as i32) + (2 as i32));
    env.set_fix::<i32>(stats + 12, __t3);
    __pc = 5;
    }
    7 => {
    let __t4 = ((env.fix::<i32>(stats + 8) as i32) + (1 as i32));
    env.set_fix::<i32>(stats + 8, __t4);
    __pc = 6;
    }
    8 => {
    let __t5 = ((env.fix::<i32>(stats + 4) as i32) + (64 as i32));
    env.set_fix::<i32>(stats + 4, __t5);
    __pc = 7;
    }
    9 => {
    let __t6 = p;
    p = env.ptr_add(__t6, 4);
    __pc = 8;
    }
    10 => {
    __pc = 2;
    }
    11 => {
    let __t7 = ((env.fix::<i32>(stats + 12) as i32) + (2 as i32));
    env.set_fix::<i32>(stats + 12, __t7);
    __pc = 10;
    }
    12 => {
    let __t8 = ((env.fix::<i32>(stats + 8) as i32) + (1 as i32));
    env.set_fix::<i32>(stats + 8, __t8);
    __pc = 11;
    }
    13 => {
    let __t9 = ((env.fix::<i32>(stats + 4) as i32) + (48 as i32));
    env.set_fix::<i32>(stats + 4, __t9);
    __pc = 12;
    }
    14 => {
    let __t10 = p;
    p = env.ptr_add(__t10, 4);
    __pc = 13;
    }
    15 => {
    __pc = 2;
    }
    16 => {
    let __t11 = ((env.fix::<i32>(stats + 12) as i32) + (3 as i32));
    env.set_fix::<i32>(stats + 12, __t11);
    __pc = 15;
    }
    17 => {
    let __t12 = ((env.fix::<i32>(stats + 8) as i32) + (1 as i32));
    env.set_fix::<i32>(stats + 8, __t12);
    __pc = 16;
    }
    18 => {
    let __t13 = ((env.fix::<i32>(stats + 4) as i32) + (80 as i32));
    env.set_fix::<i32>(stats + 4, __t13);
    __pc = 17;
    }
    19 => {
    let __t14 = p;
    p = env.ptr_add(__t14, 4);
    __pc = 18;
    }
    20 => {
    __pc = 2;
    }
    21 => {
    let __t15 = ((env.fix::<i32>(stats + 12) as i32) + (3 as i32));
    env.set_fix::<i32>(stats + 12, __t15);
    __pc = 20;
    }
    22 => {
    let __t16 = ((env.fix::<i32>(stats + 8) as i32) + (1 as i32));
    env.set_fix::<i32>(stats + 8, __t16);
    __pc = 21;
    }
    23 => {
    let __t17 = ((env.fix::<i32>(stats + 4) as i32) + (64 as i32));
    env.set_fix::<i32>(stats + 4, __t17);
    __pc = 22;
    }
    24 => {
    let __t18 = p;
    p = env.ptr_add(__t18, 4);
    __pc = 23;
    }
    25 => {
    __pc = 2;
    }
    26 => {
    let __t19 = ((env.fix::<i32>(stats + 12) as i32) + (1 as i32));
    env.set_fix::<i32>(stats + 12, __t19);
    __pc = 25;
    }
    27 => {
    let __t20 = ((env.fix::<i32>(stats + 8) as i32) + (1 as i32));
    env.set_fix::<i32>(stats + 8, __t20);
    __pc = 26;
    }
    28 => {
    let __t21 = ((env.fix::<i32>(stats + 4) as i32) + (48 as i32));
    env.set_fix::<i32>(stats + 4, __t21);
    __pc = 27;
    }
    29 => {
    let __t22 = env.ptr_add(p, (((2 as i64)) * 4));
    p = __t22;
    __pc = 28;
    }
    30 => {
    __pc = 2;
    }
    31 => {
    let __t23 = ((env.fix::<i32>(stats + 12) as i32) + (1 as i32));
    env.set_fix::<i32>(stats + 12, __t23);
    __pc = 30;
    }
    32 => {
    let __t24 = ((env.fix::<i32>(stats + 8) as i32) + (1 as i32));
    env.set_fix::<i32>(stats + 8, __t24);
    __pc = 31;
    }
    33 => {
    let __t25 = ((env.fix::<i32>(stats + 4) as i32) + (48 as i32));
    env.set_fix::<i32>(stats + 4, __t25);
    __pc = 32;
    }
    34 => {
    let __t26 = p;
    p = env.ptr_add(__t26, 4);
    __pc = 33;
    }
    35 => {
    __pc = 2;
    }
    36 => {
    let __t27 = ((env.fix::<i32>(stats + 12) as i32) + (1 as i32));
    env.set_fix::<i32>(stats + 12, __t27);
    __pc = 35;
    }
    37 => {
    let __t28 = ((env.fix::<i32>(stats + 8) as i32) + (1 as i32));
    env.set_fix::<i32>(stats + 8, __t28);
    __pc = 36;
    }
    38 => {
    let __t29 = ((env.fix::<i32>(stats + 4) as i32) + (48 as i32));
    env.set_fix::<i32>(stats + 4, __t29);
    __pc = 37;
    }
    39 => {
    let __t30 = p;
    p = env.ptr_add(__t30, 4);
    __pc = 38;
    }
    40 => {
    __pc = 2;
    }
    41 => {
    let __t31 = ((env.fix::<i32>(stats + 12) as i32) + (1 as i32));
    env.set_fix::<i32>(stats + 12, __t31);
    __pc = 40;
    }
    42 => {
    let __t32 = ((env.fix::<i32>(stats + 8) as i32) + (1 as i32));
    env.set_fix::<i32>(stats + 8, __t32);
    __pc = 41;
    }
    43 => {
    let __t33 = ((env.fix::<i32>(stats + 4) as i32) + (64 as i32));
    env.set_fix::<i32>(stats + 4, __t33);
    __pc = 42;
    }
    44 => {
    let __t34 = p;
    p = env.ptr_add(__t34, 4);
    __pc = 43;
    }
    45 => {
    __pc = 2;
    }
    46 => {
    let __t35 = ((env.fix::<i32>(stats + 12) as i32) + (3 as i32));
    env.set_fix::<i32>(stats + 12, __t35);
    __pc = 45;
    }
    47 => {
    let __t36 = ((env.fix::<i32>(stats + 8) as i32) + (3 as i32));
    env.set_fix::<i32>(stats + 8, __t36);
    __pc = 46;
    }
    48 => {
    let __t37 = ((env.fix::<i32>(stats + 4) as i32) + (144 as i32));
    env.set_fix::<i32>(stats + 4, __t37);
    __pc = 47;
    }
    49 => {
    __pc = 2;
    }
    50 => {
    let __t38 = ((env.fix::<i32>(stats + 12) as i32) + (2 as i32));
    env.set_fix::<i32>(stats + 12, __t38);
    __pc = 49;
    }
    51 => {
    let __t39 = ((env.fix::<i32>(stats + 8) as i32) + (2 as i32));
    env.set_fix::<i32>(stats + 8, __t39);
    __pc = 50;
    }
    52 => {
    let __t40 = ((env.fix::<i32>(stats + 4) as i32) + (96 as i32));
    env.set_fix::<i32>(stats + 4, __t40);
    __pc = 51;
    }
    53 => {
    let __t41 = p;
    p = env.ptr_add(__t41, 4);
    __pc = 52;
    }
    54 => {
    __pc = 2;
    }
    55 => {
    let __t42 = ((env.fix::<i32>(stats + 12) as i32) + (3 as i32));
    env.set_fix::<i32>(stats + 12, __t42);
    __pc = 54;
    }
    56 => {
    let __t43 = ((env.fix::<i32>(stats + 8) as i32) + (3 as i32));
    env.set_fix::<i32>(stats + 8, __t43);
    __pc = 55;
    }
    57 => {
    let __t44 = ((env.fix::<i32>(stats + 4) as i32) + (144 as i32));
    env.set_fix::<i32>(stats + 4, __t44);
    __pc = 56;
    }
    58 => {
    __pc = 2;
    }
    59 => {
    let __t45 = ((env.fix::<i32>(stats + 12) as i32) + (1 as i32));
    env.set_fix::<i32>(stats + 12, __t45);
    __pc = 58;
    }
    60 => {
    let __t46 = ((env.fix::<i32>(stats + 8) as i32) + (1 as i32));
    env.set_fix::<i32>(stats + 8, __t46);
    __pc = 59;
    }
    61 => {
    let __t47 = ((env.fix::<i32>(stats + 4) as i32) + (48 as i32));
    env.set_fix::<i32>(stats + 4, __t47);
    __pc = 60;
    }
    62 => {
    let __t48 = p;
    p = env.ptr_add(__t48, 4);
    __pc = 61;
    }
    63 => {
    return;
    __pc = 62;
    }
    64 => {
    let __sw: i64 = ((env.fix::<u32>(p) as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 63 } else if __sw == ((6 as i64) as i64) { 62 } else if __sw == ((7 as i64) as i64) { 57 } else if __sw == ((12 as i64) as i64) { 53 } else if __sw == ((13 as i64) as i64) { 48 } else if __sw == ((16 as i64) as i64) { 44 } else if __sw == ((17 as i64) as i64) { 39 } else if __sw == ((18 as i64) as i64) { 34 } else if __sw == ((19 as i64) as i64) { 29 } else if __sw == ((14 as i64) as i64) { 24 } else if __sw == ((15 as i64) as i64) { 19 } else if __sw == ((20 as i64) as i64) { 14 } else if __sw == ((21 as i64) as i64) { 9 } else if __sw == ((3 as i64) as i64) { 4 } else if __sw == ((4 as i64) as i64) { 4 } else if __sw == ((5 as i64) as i64) { 4 } else if __sw == ((24 as i64) as i64) { 4 } else { 2 };
    }
    65 => {
    end = env.ptr_add(p, (((env.fix::<i32>(buf + 4) as i64)) * 4));
    __pc = 1;
    }
    66 => {
    p = env.fix::<u32>(buf + 0);
    __pc = 65;
    }
    _ => { break; }
    }
    }
}
