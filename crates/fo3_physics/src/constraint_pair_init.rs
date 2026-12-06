//! 拘束データの値ペア初期化のモデル。
//!
//! 各本体は対象の整数ペアへ即値を格納する。無条件形は2つの値を
//! 決まった順序 (添字 1 の次に添字 0) で書き、条件形は真偽引数が
//! 真なら本体ごとのペアを、偽なら両方ゼロを同じ順序で書く。

/// Limitedhingeconstraintdata の値ペアを初期化する: 添字 1 へ 8、添字 0 へ 80 を書く。
pub fn init_limitedhingeconstraintdata_pair(values: &mut [i32; 2]) {
    values[1] = 8;
    values[0] = 0x50;
}

/// Pointtopathconstraintdata の値ペアを初期化する: 添字 1 へ 7、添字 0 へ 60 を書く。
pub fn init_pointtopathconstraintdata_pair(values: &mut [i32; 2]) {
    values[1] = 7;
    values[0] = 0x3c;
}

/// Prismaticconstraintdata の値ペアを初期化する: 添字 1 へ 8、添字 0 へ 72 を書く。
pub fn init_prismaticconstraintdata_pair(values: &mut [i32; 2]) {
    values[1] = 8;
    values[0] = 0x48;
}

/// Hingelimitsdata の値ペアを初期化する: 添字 1 へ 3、添字 0 へ 28 を書く。
pub fn init_hingelimitsdata_pair(values: &mut [i32; 2]) {
    values[1] = 3;
    values[0] = 0x1c;
}

/// Ragdolllimitsdata の値ペアを初期化する: 添字 1 へ 3、添字 0 へ 28 を書く。
pub fn init_ragdolllimitsdata_pair(values: &mut [i32; 2]) {
    values[1] = 3;
    values[0] = 0x1c;
}

/// Simplecontactconstraintdata の値ペアを初期化する: 添字 1 へ 0、添字 0 へ 0 を書く。
pub fn init_simplecontactconstraintdata_pair(values: &mut [i32; 2]) {
    values[1] = 0;
    values[0] = 0;
}

/// Hingeconstraintdata の値ペアを条件付きで初期化する: 真なら添字 1 へ 5、添字 0 へ 40 を書き、偽なら両方ゼロを書く。
pub fn init_hingeconstraintdata_pair_conditional(flag: bool, values: &mut [i32; 2]) {
    if flag {
        values[1] = 5;
        values[0] = 0x28;
    } else {
        values[1] = 0;
        values[0] = 0;
    }
}

/// Pointtoplaneconstraintdata の値ペアを条件付きで初期化する: 真なら添字 1 へ 1、添字 0 へ 8 を書き、偽なら両方ゼロを書く。
pub fn init_pointtoplaneconstraintdata_pair_conditional(flag: bool, values: &mut [i32; 2]) {
    if flag {
        values[1] = 1;
        values[0] = 8;
    } else {
        values[1] = 0;
        values[0] = 0;
    }
}

/// Rotationalconstraintdata の値ペアを条件付きで初期化する: 真なら添字 1 へ 3、添字 0 へ 24 を書き、偽なら両方ゼロを書く。
pub fn init_rotationalconstraintdata_pair_conditional(flag: bool, values: &mut [i32; 2]) {
    if flag {
        values[1] = 3;
        values[0] = 0x18;
    } else {
        values[1] = 0;
        values[0] = 0;
    }
}

/// Rotationalconstraintdata の値ペアを条件付きで初期化する: 真なら添字 1 へ 3、添字 0 へ 24 を書き、偽なら両方ゼロを書く。
pub fn init_rotationalconstraintdata_pair_conditional_at_0x00a71120(flag: bool, values: &mut [i32; 2]) {
    if flag {
        values[1] = 3;
        values[0] = 0x18;
    } else {
        values[1] = 0;
        values[0] = 0;
    }
}

/// Stiffspringconstraintdata の値ペアを条件付きで初期化する: 真なら添字 1 へ 1、添字 0 へ 8 を書き、偽なら両方ゼロを書く。
pub fn init_stiffspringconstraintdata_pair_conditional(flag: bool, values: &mut [i32; 2]) {
    if flag {
        values[1] = 1;
        values[0] = 8;
    } else {
        values[1] = 0;
        values[0] = 0;
    }
}

/// Pulleyconstraintdata の値ペアを条件付きで初期化する: 真なら添字 1 へ 1、添字 0 へ 8 を書き、偽なら両方ゼロを書く。
pub fn init_pulleyconstraintdata_pair_conditional(flag: bool, values: &mut [i32; 2]) {
    if flag {
        values[1] = 1;
        values[0] = 8;
    } else {
        values[1] = 0;
        values[0] = 0;
    }
}

#[cfg(test)]
#[allow(dead_code)]
mod tests {
    use super::*;
    #[test]
    fn init_limitedhingeconstraintdata_pair_values() {
        let mut p = [9, 9];
        init_limitedhingeconstraintdata_pair(&mut p);
        assert_eq!(p, [0x50, 8]);
    }
    #[test]
    fn init_pointtopathconstraintdata_pair_values() {
        let mut p = [9, 9];
        init_pointtopathconstraintdata_pair(&mut p);
        assert_eq!(p, [0x3c, 7]);
    }
    #[test]
    fn init_prismaticconstraintdata_pair_values() {
        let mut p = [9, 9];
        init_prismaticconstraintdata_pair(&mut p);
        assert_eq!(p, [0x48, 8]);
    }
    #[test]
    fn init_hingelimitsdata_pair_values() {
        let mut p = [9, 9];
        init_hingelimitsdata_pair(&mut p);
        assert_eq!(p, [0x1c, 3]);
    }
    #[test]
    fn init_ragdolllimitsdata_pair_values() {
        let mut p = [9, 9];
        init_ragdolllimitsdata_pair(&mut p);
        assert_eq!(p, [0x1c, 3]);
    }
    #[test]
    fn init_simplecontactconstraintdata_pair_values() {
        let mut p = [9, 9];
        init_simplecontactconstraintdata_pair(&mut p);
        assert_eq!(p, [0, 0]);
    }
    #[test]
    fn init_hingeconstraintdata_pair_conditional_values() {
        let mut p = [9, 9];
        init_hingeconstraintdata_pair_conditional(true, &mut p);
        assert_eq!(p, [0x28, 5]);
        init_hingeconstraintdata_pair_conditional(false, &mut p);
        assert_eq!(p, [0, 0]);
    }
    #[test]
    fn init_pointtoplaneconstraintdata_pair_conditional_values() {
        let mut p = [9, 9];
        init_pointtoplaneconstraintdata_pair_conditional(true, &mut p);
        assert_eq!(p, [8, 1]);
        init_pointtoplaneconstraintdata_pair_conditional(false, &mut p);
        assert_eq!(p, [0, 0]);
    }
    #[test]
    fn init_rotationalconstraintdata_pair_conditional_values() {
        let mut p = [9, 9];
        init_rotationalconstraintdata_pair_conditional(true, &mut p);
        assert_eq!(p, [0x18, 3]);
        init_rotationalconstraintdata_pair_conditional(false, &mut p);
        assert_eq!(p, [0, 0]);
    }
    #[test]
    fn init_rotationalconstraintdata_pair_conditional_at_0x00a71120_values() {
        let mut p = [9, 9];
        init_rotationalconstraintdata_pair_conditional_at_0x00a71120(true, &mut p);
        assert_eq!(p, [0x18, 3]);
        init_rotationalconstraintdata_pair_conditional_at_0x00a71120(false, &mut p);
        assert_eq!(p, [0, 0]);
    }
    #[test]
    fn init_stiffspringconstraintdata_pair_conditional_values() {
        let mut p = [9, 9];
        init_stiffspringconstraintdata_pair_conditional(true, &mut p);
        assert_eq!(p, [8, 1]);
        init_stiffspringconstraintdata_pair_conditional(false, &mut p);
        assert_eq!(p, [0, 0]);
    }
    #[test]
    fn init_pulleyconstraintdata_pair_conditional_values() {
        let mut p = [9, 9];
        init_pulleyconstraintdata_pair_conditional(true, &mut p);
        assert_eq!(p, [8, 1]);
        init_pulleyconstraintdata_pair_conditional(false, &mut p);
        assert_eq!(p, [0, 0]);
    }
}
