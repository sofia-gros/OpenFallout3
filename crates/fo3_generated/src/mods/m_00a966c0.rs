pub fn g00a966c0_m_FUN_00a966c0_0(env: &mut Env, this_: u32, mut left: i32, mut right: i32) -> () {
    let mut iLeft: i32 = 0;
    let mut iRight: i32 = 0;
    let mut usValue: u16 = 0;
    let mut fPivotValue: f32 = 0.0;
    let mut pivot: i32 = 0;
    let mut __pc: u32 = 23;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if ((right as i32) > (pivot as i32)) { 1 } else { 0 };
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = if ((left as i32) < (pivot as i32)) { 3 } else { 2 };
    }
    5 => {
    let __t1 = iRight;
    right = __t1;
    __pc = 4;
    }
    6 => {
    let __t2 = iLeft;
    left = __t2;
    __pc = 5;
    }
    7 => {
    pivot = left;
    __pc = 6;
    }
    8 => {
    let __t3 = usValue;
    env.set_fix::<u16>((env.fix::<u32>(this_ + 68) + ((left as u32) * 2)), __t3);
    __pc = 7;
    }
    9 => {
    __pc = if ((left as i32) < (right as i32)) { 18 } else { 8 };
    }
    10 => {
    let __t4 = right;
    right = ((__t4) - 1);
    __pc = 9;
    }
    11 => {
    let __t5 = env.fix::<u16>(env.fix::<u32>(this_ + 68) + ((left as u32) * 2));
    env.set_fix::<u16>((env.fix::<u32>(this_ + 68) + ((right as u32) * 2)), __t5);
    __pc = 10;
    }
    12 => {
    __pc = if ((left as i32) != (right as i32)) { 11 } else { 9 };
    }
    13 => {
    __pc = if (((env.fix::<f32>(env.fix::<u32>(this_ + 72) + ((env.fix::<u16>(env.fix::<u32>(this_ + 68) + ((left as u32) * 2)) as u32) * 4)) as f64) >= (fPivotValue as f64)) && ((left as i32) < (right as i32))) { 14 } else { 12 };
    }
    14 => {
    let __t6 = left;
    left = ((__t6) + 1);
    __pc = 13;
    }
    15 => {
    let __t7 = left;
    left = ((__t7) + 1);
    __pc = 13;
    }
    16 => {
    let __t8 = env.fix::<u16>(env.fix::<u32>(this_ + 68) + ((right as u32) * 2));
    env.set_fix::<u16>((env.fix::<u32>(this_ + 68) + ((left as u32) * 2)), __t8);
    __pc = 15;
    }
    17 => {
    __pc = if ((left as i32) != (right as i32)) { 16 } else { 13 };
    }
    18 => {
    __pc = if (((env.fix::<f32>(env.fix::<u32>(this_ + 72) + ((env.fix::<u16>(env.fix::<u32>(this_ + 68) + ((right as u32) * 2)) as u32) * 4)) as f64) <= (fPivotValue as f64)) && ((left as i32) < (right as i32))) { 19 } else { 17 };
    }
    19 => {
    let __t9 = right;
    right = ((__t9) - 1);
    __pc = 18;
    }
    20 => {
    fPivotValue = env.fix::<f32>(env.fix::<u32>(this_ + 72) + ((env.fix::<u16>(env.fix::<u32>(this_ + 68) + ((left as u32) * 2)) as u32) * 4));
    __pc = 9;
    }
    21 => {
    usValue = env.fix::<u16>(env.fix::<u32>(this_ + 68) + ((left as u32) * 2));
    __pc = 20;
    }
    22 => {
    iRight = right;
    __pc = 21;
    }
    23 => {
    iLeft = left;
    __pc = 22;
    }
    _ => { break; }
    }
    }
}
