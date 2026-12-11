pub fn g0057a970_fn_0(env: &mut Env, result: u32, firstTable: u32, secondTable: u32, which: i32, firstIndexSource: u32, secondIndexSource: u32) -> () {
    let mut offset: i32 = 0;
    let mut tableOne: u32 = 0;
    let mut tableTwo: u32 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i32>(tableTwo + ((((env.fix::<i32>(secondIndexSource) as i32) + (offset as i32)) as u32) * 4));
    env.set_fix::<i32>((result + ((3 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<i32>(tableTwo + ((((env.fix::<i32>(firstIndexSource) as i32) + (offset as i32)) as u32) * 4));
    env.set_fix::<i32>((result + ((2 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    tableTwo = (secondTable as u32);
    __pc = 2;
    }
    4 => {
    let __t3 = (0 as i32);
    env.set_fix::<i32>((result + ((2 as u32) * 4)), __t3);
    __pc = 0;
    }
    5 => {
    let __t4 = (0 as i32);
    env.set_fix::<i32>((result + ((3 as u32) * 4)), __t4);
    __pc = 4;
    }
    6 => {
    __pc = if (secondTable != 0) { 3 } else { 5 };
    }
    7 => {
    let __t5 = env.fix::<i32>(tableOne + ((((env.fix::<i32>(secondIndexSource) as i32) + (offset as i32)) as u32) * 4));
    env.set_fix::<i32>((result + ((1 as u32) * 4)), __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = env.fix::<i32>(tableOne + ((((env.fix::<i32>(firstIndexSource) as i32) + (offset as i32)) as u32) * 4));
    env.set_fix::<i32>((result + ((0 as u32) * 4)), __t6);
    __pc = 7;
    }
    9 => {
    tableOne = (firstTable as u32);
    __pc = 8;
    }
    10 => {
    offset = ((56 as i32) + (((which as i32) * (4 as i32)) as i32));
    __pc = 9;
    }
    11 => {
    return;
    __pc = 10;
    }
    12 => {
    __pc = if (firstTable == 0) { 11 } else { 10 };
    }
    _ => { break; }
    }
    }
}
