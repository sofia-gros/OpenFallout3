pub fn g00ab9fe0_m_FUN_00ab9fe0_0(env: &mut Env, this_: u32, other: u32) -> bool {
    let mut rhs3: u32 = 0;
    let mut lhsCountB: u32 = 0;
    let mut rhsCount: u32 = 0;
    let mut i: u32 = 0;
    let mut n3: u32 = 0;
    let mut item: u32 = 0;
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 3;
    }
    3 => {
    let __t2 = env.fix::<u32>(this_ + 20);
    n3 = __t2;
    __pc = if ((i as u32) < (__t2 as u32)) { 6 } else { 1 };
    }
    4 => {
    return false;
    __pc = 2;
    }
    5 => {
    __pc = if (env.fix::<u32>(item) != env.fix::<u32>(env.fix::<u32>(rhs3 + 16) + ((i as u32) * 4))) { 4 } else { 2 };
    }
    6 => {
    item = (env.fix::<u32>(this_ + 16) + ((i as u32) * 4));
    __pc = 5;
    }
    7 => {
    let __t3 = (0 as u32);
    i = __t3;
    __pc = 3;
    }
    8 => {
    __pc = 7;
    }
    9 => {
    __pc = 8;
    }
    10 => {
    return false;
    __pc = 9;
    }
    11 => {
    __pc = if ((lhsCountB as u32) != (rhsCount as u32)) { 10 } else { 9 };
    }
    12 => {
    rhsCount = env.fix::<u32>(rhs3 + 20);
    __pc = 11;
    }
    13 => {
    lhsCountB = env.fix::<u32>(this_ + 20);
    __pc = 12;
    }
    14 => {
    rhs3 = other;
    __pc = 13;
    }
    15 => {
    return false;
    __pc = 14;
    }
    16 => {
    __pc = if (other == 0) { 15 } else { 14 };
    }
    _ => { break; }
    }
    }
    return false;
}
