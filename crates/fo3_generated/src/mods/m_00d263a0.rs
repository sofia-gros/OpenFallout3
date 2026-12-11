pub fn g00d263a0_m_GetNextKey_0(env: &mut Env, this_: u32, key: u32) -> i32 {
    let mut hi: u32 = 0;
    let mut idx: u32 = 0;
    let mut uiLimit: u32 = 0;
    let mut uiLimit2: u32 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((((hi as u32) << ((15) as u32)) as u32) + (idx as u32)) as u32) * (2 as u32)) as i32);
    __pc = 0;
    }
    2 => {
    return (-1);
    __pc = 1;
    }
    3 => {
    __pc = if ((hi as u32) == (uiLimit2 as u32)) { 2 } else { 1 };
    }
    4 => {
    let __t1 = (0 as u32);
    idx = __t1;
    __pc = 3;
    }
    5 => {
    let __t2 = hi;
    hi = ((__t2) + 1);
    __pc = 4;
    }
    6 => {
    uiLimit2 = (((env.fix::<i32>(env.fix::<u32>(this_ + 8) + 20) as i32) - (1 as i32)) as u32);
    __pc = 5;
    }
    7 => {
    __pc = if ((idx as u32) == (uiLimit as u32)) { 6 } else { 1 };
    }
    8 => {
    uiLimit = (((env.fix::<i32>(env.fix::<u32>(this_ + 8) + 16) as i32) - (1 as i32)) as u32);
    __pc = 7;
    }
    9 => {
    idx = ((((((key as u32) >> ((1) as u32)) as u32) & (7 as u32)) as u32) + (1 as u32));
    __pc = 8;
    }
    10 => {
    hi = ((key as u32) >> ((16) as u32));
    __pc = 9;
    }
    11 => {
    return (((key as u32) | (1 as u32)) as i32);
    __pc = 10;
    }
    12 => {
    __pc = if ((((key as u32) & (1 as u32)) as u32) == (0 as u32)) { 11 } else { 10 };
    }
    _ => { break; }
    }
    }
    return 0;
}
