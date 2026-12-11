pub fn g007585c0_m_FUN_007585c0_0(env: &mut Env, this_: u32) -> () {
    let mut head: u32 = 0;
    let mut count: i32 = 0;
    let mut node: u32 = 0;
    let mut pass: i32 = 0;
    let mut swapped: bool = false;
    let mut first: u32 = 0;
    let mut j: u32 = 0;
    let mut p: u32 = 0;
    let mut q: u32 = 0;
    let mut __pc: u32 = 27;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t7 = pass;
    pass = ((__t7) - 1);
    __pc = 2;
    }
    2 => {
    __pc = if (pass != 0) { 15 } else { 0 };
    }
    3 => {
    let __t1 = env.fix::<u32>(first + 4);
    first = __t1;
    __pc = 1;
    }
    4 => {
    let __t5 = env.fix::<u32>(j + 4);
    j = __t5;
    __pc = 5;
    }
    5 => {
    __pc = if (j != PTR_NULL) { 11 } else { 3 };
    }
    6 => {
    let __t2 = true;
    swapped = __t2;
    __pc = 4;
    }
    7 => {
    let __t3 = p;
    env.set_fix::<u32>(j + 0, __t3);
    __pc = 6;
    }
    8 => {
    let __t4 = q;
    env.set_fix::<u32>(first + 0, __t4);
    __pc = 7;
    }
    9 => {
    __pc = if ((env.fix::<i32>((env.ptr_add((p as u32), (24 as i64)) as u32)) as i32) > (env.fix::<i32>((env.ptr_add((q as u32), (24 as i64)) as u32)) as i32)) { 8 } else { 4 };
    }
    10 => {
    q = env.fix::<u32>(j + 0);
    __pc = 9;
    }
    11 => {
    p = env.fix::<u32>(first + 0);
    __pc = 10;
    }
    12 => {
    j = first;
    __pc = 5;
    }
    13 => {
    let __t6 = false;
    swapped = __t6;
    __pc = 12;
    }
    14 => {
    __pc = 0;
    }
    15 => {
    __pc = if (!swapped) { 14 } else { 13 };
    }
    16 => {
    first = head;
    __pc = 2;
    }
    17 => {
    swapped = true;
    __pc = 16;
    }
    18 => {
    pass = count;
    __pc = 17;
    }
    19 => {
    let __t9 = env.fix::<u32>(node + 4);
    node = __t9;
    __pc = 20;
    }
    20 => {
    __pc = if (node != PTR_NULL) { 22 } else { 18 };
    }
    21 => {
    let __t8 = count;
    count = ((__t8) + 1);
    __pc = 19;
    }
    22 => {
    __pc = if (env.fix::<u32>(node + 0) != PTR_NULL) { 21 } else { 19 };
    }
    23 => {
    node = head;
    __pc = 20;
    }
    24 => {
    count = 0;
    __pc = 23;
    }
    25 => {
    return;
    __pc = 24;
    }
    26 => {
    __pc = if (!(head != PTR_NULL)) { 25 } else { 24 };
    }
    27 => {
    head = ((this_ + 92) + 0);
    __pc = 26;
    }
    _ => { break; }
    }
    }
}
