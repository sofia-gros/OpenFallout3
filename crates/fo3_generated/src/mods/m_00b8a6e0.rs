pub fn g00b8a6e0_m_FUN_00b8a6e0_0(env: &mut Env, this_: u32, mut iSlot: i32, arg1: u32, arg2: u32) -> () {
    let mut value0: f32 = 0.0;
    let mut value1: f32 = 0.0;
    let mut zero: f32 = 0.0;
    let mut num0: f32 = 0.0;
    let mut num1: f32 = 0.0;
    let mut output: u32 = 0;
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = zero;
    env.set_fix::<f32>((output + ((((iSlot as i32) + (3 as i32)) as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = zero;
    env.set_fix::<f32>((output + ((((iSlot as i32) + (2 as i32)) as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = value1;
    env.set_fix::<f32>((output + ((((iSlot as i32) + (1 as i32)) as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = value0;
    env.set_fix::<f32>((output + ((iSlot as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = ((iSlot as i32) << ((2) as u32));
    iSlot = __t5;
    __pc = 4;
    }
    6 => {
    output = env.fix::<u32>(this_ + 60);
    __pc = 5;
    }
    7 => {
    let __t6 = (((env.g::<f64>(141) as f64) / (num1 as f64)) as f32);
    value1 = __t6;
    __pc = 6;
    }
    8 => {
    num1 = (arg2 as f32);
    __pc = 7;
    }
    9 => {
    let __t7 = (((env.g::<f64>(141) as f64) / (num0 as f64)) as f32);
    value0 = __t7;
    __pc = 8;
    }
    10 => {
    num0 = (arg1 as f32);
    __pc = 9;
    }
    11 => {
    let __t8 = zero;
    value1 = __t8;
    __pc = 6;
    }
    12 => {
    let __t9 = zero;
    value0 = __t9;
    __pc = 11;
    }
    13 => {
    __pc = if (((iSlot as i32) == (0 as i32)) || ((env.fix::<u8>((this_ as u32) + ((((iSlot as i32) + (84 as i32)) as u32) * 1)) as i32) != (0 as i32))) { 10 } else { 12 };
    }
    14 => {
    zero = 0.0f32;
    __pc = 13;
    }
    15 => {
    __pc = if ((iSlot as i32) < (3 as i32)) { 14 } else { 0 };
    }
    16 => {
    __pc = 15;
    }
    17 => {
    __pc = 16;
    }
    _ => { break; }
    }
    }
}
