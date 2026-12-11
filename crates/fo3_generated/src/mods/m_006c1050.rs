pub fn g006c1050_fn_0(env: &mut Env, key: i32) -> u32 {
    let mut result: u32 = 0;
    let mut node: u32 = 0;
    let mut found: bool = false;
    let mut item: u32 = 0;
    let mut __pc: u32 = 14;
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
    __pc = if (node != PTR_NULL) { 11 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    __pc = 2;
    }
    4 => {
    let __t2 = true;
    found = __t2;
    __pc = 3;
    }
    5 => {
    let __t3 = item;
    result = __t3;
    __pc = 4;
    }
    6 => {
    __pc = if ((key as i32) == (env.fix::<i32>(item + 0) as i32)) { 5 } else { 3 };
    }
    7 => {
    item = env.fix::<u32>(node + 0);
    __pc = 6;
    }
    8 => {
    __pc = 1;
    }
    9 => {
    __pc = if found { 8 } else { 7 };
    }
    10 => {
    __pc = 1;
    }
    11 => {
    __pc = if ((!(env.fix::<u32>(node + 4) != PTR_NULL)) && (!(env.fix::<u32>(node + 0) != PTR_NULL))) { 10 } else { 9 };
    }
    12 => {
    found = false;
    __pc = 11;
    }
    13 => {
    node = env.obj_base(38, 60);
    __pc = 12;
    }
    14 => {
    result = (0 as u32);
    __pc = 13;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
