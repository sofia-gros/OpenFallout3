pub fn g00547c50_m_FUN_00547c50_0(env: &mut Env, this_: u32) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<i32>(p + ((14 as u32) * 4)) as u32)).swap_bytes() as i32);
    env.set_fix::<i32>((p + ((14 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((env.fix::<i32>(p + ((13 as u32) * 4)) as u32)).swap_bytes() as i32);
    env.set_fix::<i32>((p + ((13 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (((env.fix::<i32>(p + ((12 as u32) * 4)) as u32)).swap_bytes() as i32);
    env.set_fix::<i32>((p + ((12 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (((env.fix::<i32>(p + ((11 as u32) * 4)) as u32)).swap_bytes() as i32);
    env.set_fix::<i32>((p + ((11 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (((env.fix::<i32>(p + ((10 as u32) * 4)) as u32)).swap_bytes() as i32);
    env.set_fix::<i32>((p + ((10 as u32) * 4)), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (((env.fix::<i32>(p + ((9 as u32) * 4)) as u32)).swap_bytes() as i32);
    env.set_fix::<i32>((p + ((9 as u32) * 4)), __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (((env.fix::<i32>(p + ((8 as u32) * 4)) as u32)).swap_bytes() as i32);
    env.set_fix::<i32>((p + ((8 as u32) * 4)), __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = (((env.fix::<i32>(p + ((7 as u32) * 4)) as u32)).swap_bytes() as i32);
    env.set_fix::<i32>((p + ((7 as u32) * 4)), __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = (((env.fix::<i32>(p + ((6 as u32) * 4)) as u32)).swap_bytes() as i32);
    env.set_fix::<i32>((p + ((6 as u32) * 4)), __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = (((env.fix::<i32>(p + ((5 as u32) * 4)) as u32)).swap_bytes() as i32);
    env.set_fix::<i32>((p + ((5 as u32) * 4)), __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = (((env.fix::<i32>(p + ((4 as u32) * 4)) as u32)).swap_bytes() as i32);
    env.set_fix::<i32>((p + ((4 as u32) * 4)), __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = (((env.fix::<i32>(p + ((3 as u32) * 4)) as u32)).swap_bytes() as i32);
    env.set_fix::<i32>((p + ((3 as u32) * 4)), __t12);
    __pc = 11;
    }
    13 => {
    let __t13 = (((env.fix::<i32>(p + ((2 as u32) * 4)) as u32)).swap_bytes() as i32);
    env.set_fix::<i32>((p + ((2 as u32) * 4)), __t13);
    __pc = 12;
    }
    14 => {
    let __t14 = (((env.fix::<i32>(p + ((1 as u32) * 4)) as u32)).swap_bytes() as i32);
    env.set_fix::<i32>((p + ((1 as u32) * 4)), __t14);
    __pc = 13;
    }
    15 => {
    let __t15 = (((env.fix::<i32>(p + ((0 as u32) * 4)) as u32)).swap_bytes() as i32);
    env.set_fix::<i32>((p + ((0 as u32) * 4)), __t15);
    __pc = 14;
    }
    16 => {
    p = (this_ + 0);
    __pc = 15;
    }
    _ => { break; }
    }
    }
}
