pub fn g00a72330_m_FUN_00a72330_0(env: &mut Env, this_: u32, out: u32, idx: u32, arg2: u32) -> () {
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u32>(idx);
    env.set_fix::<u32>(idx, ((__t1) + 1));
    let __t2 = (1 as u32);
    env.set_fix::<u32>((out + ((__t1 as u32) * 4)), __t2);
    __pc = 0;
    }
    2 => {
    let __t3 = env.fix::<u32>(idx);
    env.set_fix::<u32>(idx, ((__t3) + 1));
    let __t4 = (1 as u32);
    env.set_fix::<u32>((out + ((__t3 as u32) * 4)), __t4);
    __pc = 1;
    }
    3 => {
    let __t5 = env.fix::<u32>(idx);
    env.set_fix::<u32>(idx, ((__t5) + 1));
    let __t6 = (1 as u32);
    env.set_fix::<u32>((out + ((__t5 as u32) * 4)), __t6);
    __pc = 2;
    }
    4 => {
    let __t7 = env.fix::<u32>(idx);
    env.set_fix::<u32>(idx, ((__t7) + 1));
    let __t8 = (1 as u32);
    env.set_fix::<u32>((out + ((__t7 as u32) * 4)), __t8);
    __pc = 3;
    }
    5 => {
    return;
    __pc = 4;
    }
    6 => {
    let __t9 = env.fix::<u32>(idx);
    env.set_fix::<u32>(idx, ((__t9) + 1));
    let __t10 = (2 as u32);
    env.set_fix::<u32>((out + ((__t9 as u32) * 4)), __t10);
    __pc = 5;
    }
    7 => {
    let __t11 = env.fix::<u32>(idx);
    env.set_fix::<u32>(idx, ((__t11) + 1));
    let __t12 = (2 as u32);
    env.set_fix::<u32>((out + ((__t11 as u32) * 4)), __t12);
    __pc = 6;
    }
    8 => {
    let __t13 = env.fix::<u32>(idx);
    env.set_fix::<u32>(idx, ((__t13) + 1));
    let __t14 = (2 as u32);
    env.set_fix::<u32>((out + ((__t13 as u32) * 4)), __t14);
    __pc = 7;
    }
    9 => {
    let __t15 = env.fix::<u32>(idx);
    env.set_fix::<u32>(idx, ((__t15) + 1));
    let __t16 = (2 as u32);
    env.set_fix::<u32>((out + ((__t15 as u32) * 4)), __t16);
    __pc = 8;
    }
    10 => {
    return;
    __pc = 9;
    }
    11 => {
    let __t17 = env.fix::<u32>(idx);
    env.set_fix::<u32>(idx, ((__t17) + 1));
    let __t18 = (4 as u32);
    env.set_fix::<u32>((out + ((__t17 as u32) * 4)), __t18);
    __pc = 10;
    }
    12 => {
    let __t19 = env.fix::<u32>(idx);
    env.set_fix::<u32>(idx, ((__t19) + 1));
    let __t20 = (4 as u32);
    env.set_fix::<u32>((out + ((__t19 as u32) * 4)), __t20);
    __pc = 11;
    }
    13 => {
    let __t21 = env.fix::<u32>(idx);
    env.set_fix::<u32>(idx, ((__t21) + 1));
    let __t22 = (4 as u32);
    env.set_fix::<u32>((out + ((__t21 as u32) * 4)), __t22);
    __pc = 12;
    }
    14 => {
    let __t23 = env.fix::<u32>(idx);
    env.set_fix::<u32>(idx, ((__t23) + 1));
    let __t24 = (4 as u32);
    env.set_fix::<u32>((out + ((__t23 as u32) * 4)), __t24);
    __pc = 13;
    }
    15 => {
    let __sw: i64 = ((env.fix::<u32>(this_ + 4) as i64) as i64);
    __pc = if __sw == ((4 as i64) as i64) { 14 } else if __sw == ((8 as i64) as i64) { 14 } else if __sw == ((12 as i64) as i64) { 14 } else if __sw == ((3 as i64) as i64) { 13 } else if __sw == ((7 as i64) as i64) { 13 } else if __sw == ((11 as i64) as i64) { 13 } else if __sw == ((2 as i64) as i64) { 12 } else if __sw == ((6 as i64) as i64) { 12 } else if __sw == ((10 as i64) as i64) { 12 } else if __sw == ((1 as i64) as i64) { 11 } else if __sw == ((5 as i64) as i64) { 11 } else if __sw == ((9 as i64) as i64) { 11 } else if __sw == ((16 as i64) as i64) { 9 } else if __sw == ((20 as i64) as i64) { 9 } else if __sw == ((15 as i64) as i64) { 8 } else if __sw == ((19 as i64) as i64) { 8 } else if __sw == ((14 as i64) as i64) { 7 } else if __sw == ((18 as i64) as i64) { 7 } else if __sw == ((13 as i64) as i64) { 6 } else if __sw == ((17 as i64) as i64) { 6 } else if __sw == ((24 as i64) as i64) { 4 } else if __sw == ((28 as i64) as i64) { 4 } else if __sw == ((32 as i64) as i64) { 4 } else if __sw == ((23 as i64) as i64) { 3 } else if __sw == ((27 as i64) as i64) { 3 } else if __sw == ((31 as i64) as i64) { 3 } else if __sw == ((22 as i64) as i64) { 2 } else if __sw == ((26 as i64) as i64) { 2 } else if __sw == ((30 as i64) as i64) { 2 } else if __sw == ((21 as i64) as i64) { 1 } else if __sw == ((25 as i64) as i64) { 1 } else if __sw == ((29 as i64) as i64) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
