pub fn g0063f7b0_fn_0(env: &mut Env, strA: u32, strB: u32) -> u32 {
    let mut matches: u32 = 0;
    let mut lenB: u32 = 0;
    let mut lenA: u32 = 0;
    let mut limit: u32 = 0;
    let mut i: u32 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return matches;
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (limit as u32)) { 5 } else { 1 };
    }
    4 => {
    matches = ((matches) + 1);
    __pc = 2;
    }
    5 => {
    __pc = if ((env.fix::<i8>(strA + ((i as u32) * 1)) as i8) == (env.fix::<i8>(strB + ((i as u32) * 1)) as i8)) { 4 } else { 2 };
    }
    6 => {
    i = (0 as u32);
    __pc = 3;
    }
    7 => {
    limit = (if ((lenA as u32) < (lenB as u32)) { lenA } else { lenB });
    __pc = 6;
    }
    8 => {
    lenA = (env.fix_strlen(strA) as u32);
    __pc = 7;
    }
    9 => {
    lenB = (env.fix_strlen(strB) as u32);
    __pc = 8;
    }
    10 => {
    matches = (0 as u32);
    __pc = 9;
    }
    11 => {
    return (0 as u32);
    __pc = 10;
    }
    12 => {
    __pc = if ((!(strA != PTR_NULL)) || (!(strB != PTR_NULL))) { 11 } else { 10 };
    }
    _ => { break; }
    }
    }
    return 0;
}
