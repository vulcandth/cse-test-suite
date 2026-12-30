//! docs/sources.md#flail-and-reversal
// Crystal quarters both operands above 255 max HP. Gen3 keeps the full divisor.
use super::check;
use crate::support::sides::both_sides;

both_sides!(power_200_at_4_of_97_hp, check(0xaf, 4, 97, 200));
both_sides!(power_150_at_5_of_97_hp, check(0xaf, 5, 97, 150));
both_sides!(power_150_at_10_of_97_hp, check(0xaf, 10, 97, 150));
both_sides!(power_100_at_11_of_97_hp, check(0xaf, 11, 97, 100));
both_sides!(power_100_at_20_of_97_hp, check(0xaf, 20, 97, 100));
both_sides!(power_80_at_21_of_97_hp, check(0xaf, 21, 97, 80));
both_sides!(power_80_at_34_of_97_hp, check(0xaf, 34, 97, 80));
both_sides!(power_40_at_35_of_97_hp, check(0xaf, 35, 97, 40));
both_sides!(power_40_at_66_of_97_hp, check(0xaf, 66, 97, 40));
both_sides!(power_20_at_67_of_97_hp, check(0xaf, 67, 97, 20));
both_sides!(power_200_at_13_of_316_hp, check(0xaf, 13, 316, 200));
both_sides!(power_150_at_14_of_316_hp, check(0xaf, 14, 316, 150));
both_sides!(power_150_at_32_of_316_hp, check(0xaf, 32, 316, 150));
both_sides!(power_100_at_33_of_316_hp, check(0xaf, 33, 316, 100));
both_sides!(power_100_at_65_of_316_hp, check(0xaf, 65, 316, 100));
both_sides!(power_80_at_66_of_316_hp, check(0xaf, 66, 316, 80));
both_sides!(power_80_at_111_of_316_hp, check(0xaf, 111, 316, 80));
both_sides!(power_40_at_112_of_316_hp, check(0xaf, 112, 316, 40));
both_sides!(power_40_at_217_of_316_hp, check(0xaf, 217, 316, 40));
both_sides!(power_20_at_218_of_316_hp, check(0xaf, 218, 316, 20));
both_sides!(power_200_at_13_of_325_hp, check(0xaf, 13, 325, 200));
both_sides!(power_150_at_14_of_325_hp, check(0xaf, 14, 325, 150));
both_sides!(power_150_at_33_of_325_hp, check(0xaf, 33, 325, 150));
both_sides!(power_100_at_34_of_325_hp, check(0xaf, 34, 325, 100));
both_sides!(power_100_at_67_of_325_hp, check(0xaf, 67, 325, 100));
both_sides!(power_80_at_68_of_325_hp, check(0xaf, 68, 325, 80));
both_sides!(power_80_at_114_of_325_hp, check(0xaf, 114, 325, 80));
core_only! {
    both_sides!(power_40_at_115_of_325_hp, check(0xaf, 115, 325, 40));
}
gen3_only! {
    both_sides!(
        power_80_at_115_of_325_hp,
        check(0xaf, 115, 325, 80),
        ignore_both = "Power changes one HP early. See docs/regressions.md."
    );
}
both_sides!(power_40_at_116_of_325_hp, check(0xaf, 116, 325, 40));
both_sides!(power_40_at_222_of_325_hp, check(0xaf, 222, 325, 40));
core_only! {
    both_sides!(power_20_at_223_of_325_hp, check(0xaf, 223, 325, 20));
}
gen3_only! {
    both_sides!(
        power_40_at_223_of_325_hp,
        check(0xaf, 223, 325, 40),
        ignore_both = "Power changes one HP early. See docs/regressions.md."
    );
}
both_sides!(power_20_at_224_of_325_hp, check(0xaf, 224, 325, 20));
both_sides!(power_200_at_21_of_522_hp, check(0xaf, 21, 522, 200));
both_sides!(power_150_at_22_of_522_hp, check(0xaf, 22, 522, 150));
both_sides!(power_150_at_54_of_522_hp, check(0xaf, 54, 522, 150));
both_sides!(power_100_at_55_of_522_hp, check(0xaf, 55, 522, 100));
both_sides!(power_100_at_108_of_522_hp, check(0xaf, 108, 522, 100));
both_sides!(power_80_at_109_of_522_hp, check(0xaf, 109, 522, 80));
both_sides!(power_80_at_184_of_522_hp, check(0xaf, 184, 522, 80));
both_sides!(power_40_at_185_of_522_hp, check(0xaf, 185, 522, 40));
both_sides!(power_40_at_357_of_522_hp, check(0xaf, 357, 522, 40));
core_only! {
    both_sides!(power_20_at_358_of_522_hp, check(0xaf, 358, 522, 20));
}
gen3_only! {
    both_sides!(
        power_40_at_358_of_522_hp,
        check(0xaf, 358, 522, 40),
        ignore_both = "Power changes one HP early. See docs/regressions.md."
    );
}
both_sides!(power_20_at_359_of_522_hp, check(0xaf, 359, 522, 20));
both_sides!(power_40_at_115_of_324_hp, check(0xaf, 115, 324, 40));
both_sides!(power_20_at_223_of_324_hp, check(0xaf, 223, 324, 20));
both_sides!(power_20_at_358_of_520_hp, check(0xaf, 358, 520, 20));
