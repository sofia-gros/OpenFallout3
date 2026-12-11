pub fn g00d01fc0_fn_0(env: &mut Env, pHandlePair: u32) -> () {
    let mut h: u32 = 0;
    let mut node: u32 = 0;
    let mut other: u32 = 0;
    let mut target: u32 = 0;
    let mut h2: u32 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    target = (env.ptr_add(node, (env.fix::<i8>((node as u32) + 16) as i64)) as u32);
    __pc = 1;
    }
    3 => {
    other = env.fix::<u32>(pHandlePair + 0);
    __pc = 2;
    }
    4 => {
    node = env.ptr_add((h2 as u32), (env.fix::<i8>(h2 + 5) as i64));
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<u8>(h2 + 4) as i32) == (2 as i32)) { 4 } else { 0 };
    }
    6 => {
    h2 = env.fix::<u32>(pHandlePair + 4);
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    target = (env.ptr_add(node, (env.fix::<i8>((node as u32) + 16) as i64)) as u32);
    __pc = 7;
    }
    9 => {
    other = env.fix::<u32>(pHandlePair + 4);
    __pc = 8;
    }
    10 => {
    node = env.ptr_add((h as u32), (env.fix::<i8>(h + 5) as i64));
    __pc = 9;
    }
    11 => {
    __pc = if ((env.fix::<u8>(h + 4) as i32) == (2 as i32)) { 10 } else { 6 };
    }
    12 => {
    h = env.fix::<u32>(pHandlePair + 0);
    __pc = 11;
    }
    _ => { break; }
    }
    }
}

pub fn g00d01fc0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
