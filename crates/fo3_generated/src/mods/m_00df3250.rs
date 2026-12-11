pub fn g00df3250_fn_0(env: &mut Env, arg: i32) -> i32 {
    let mut edx: u32 = 0;
    let mut eax: i32 = 0;
    let mut t: u32 = 0;
    let mut ecx: i32 = 0;
    let mut edx2: i32 = 0;
    let mut __pc: u32 = 24;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((eax as i32) + (2 as i32));
    __pc = 0;
    }
    2 => {
    let __t1 = ((eax as i32) - (edx2 as i32));
    eax = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = ((edx2 as i32) & (ecx as i32));
    edx2 = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = (!edx2);
    edx2 = __t3;
    __pc = 3;
    }
    5 => {
    let __t4 = ((edx2 as i32) >> ((1) as u32));
    edx2 = __t4;
    __pc = 4;
    }
    6 => {
    edx2 = ecx;
    __pc = 5;
    }
    7 => {
    let __t5 = (((t as u32) >> ((14) as u32)) as i32);
    ecx = __t5;
    __pc = 6;
    }
    8 => {
    let __t6 = ((edx as u16) as u32);
    t = __t6;
    __pc = 7;
    }
    9 => {
    let __t7 = ((eax as i32) + (ecx as i32));
    eax = __t7;
    __pc = 8;
    }
    10 => {
    let __t8 = ((edx as u32) << ((ecx) as u32));
    edx = __t8;
    __pc = 9;
    }
    11 => {
    let __t9 = ((ecx as i32) & (2 as i32));
    ecx = __t9;
    __pc = 10;
    }
    12 => {
    let __t10 = (((((t as u32) - (16384 as u32)) as i32) as i32) >> ((16) as u32));
    ecx = __t10;
    __pc = 11;
    }
    13 => {
    let __t11 = ((edx as u16) as u32);
    t = __t11;
    __pc = 12;
    }
    14 => {
    let __t12 = ((eax as i32) + (ecx as i32));
    eax = __t12;
    __pc = 13;
    }
    15 => {
    let __t13 = ((edx as u32) << ((ecx) as u32));
    edx = __t13;
    __pc = 14;
    }
    16 => {
    let __t14 = ((ecx as i32) & (4 as i32));
    ecx = __t14;
    __pc = 15;
    }
    17 => {
    ecx = (((((t as u32) - (4096 as u32)) as i32) as i32) >> ((16) as u32));
    __pc = 16;
    }
    18 => {
    let __t15 = ((edx as u16) as u32);
    t = __t15;
    __pc = 17;
    }
    19 => {
    let __t16 = ((edx as u32) << ((eax) as u32));
    edx = __t16;
    __pc = 18;
    }
    20 => {
    let __t17 = ((eax as i32) & (8 as i32));
    eax = __t17;
    __pc = 19;
    }
    21 => {
    let __t18 = (((((t as u32) - (256 as u32)) as i32) as i32) >> ((16) as u32));
    eax = __t18;
    __pc = 20;
    }
    22 => {
    t = ((edx as u16) as u32);
    __pc = 21;
    }
    23 => {
    __pc = 22;
    }
    24 => {
    edx = (arg as u32);
    __pc = 23;
    }
    _ => { break; }
    }
    }
    return 0;
}
