-- Under --strict a subaggregate of a multidimensional aggregate enclosed in
-- parentheses, at any depth and in any dimension, is DT0909, and so is a
-- string or bit string literal in its place: LRM 9.3.3.3 asks for an
-- aggregate or a value of the subarray, and a parenthesised expression is
-- not an aggregate, while an array type has no type of its subarrays. The
-- values are those of the default mode.
-- RUN: not downto eval --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: work.sa package t.vhd
-- CHECK-NEXT:   type work.sa.m = array (0 to 1, 0 to 3)
-- CHECK-NEXT:   type work.sa.cube = array (0 to 1, 0 to 1, 0 to 1)
-- CHECK-NEXT:   type work.sa.um = array (<>, <>)
-- CHECK-NEXT:   constant work.sa.c1 = "00001111" (0 to 1) (0 to 3)
-- CHECK-NEXT:   constant work.sa.c2 = "01011010" (0 to 1) (0 to 3)
-- CHECK-NEXT:   constant work.sa.c3 = "11110101" (0 to 1) (0 to 3)
-- CHECK-NEXT:   constant work.sa.c4 = "abcdefgh" (0 to 1) (0 to 1) (0 to 1)
-- CHECK-NEXT:   constant work.sa.c5 = "00001111" (0 to 1) (0 to 3)
-- CHECK-NEXT:   constant work.sa.c7 = "00001111" (0 to 1) (0 to 3)
-- CHECK-NEXT:   constant work.sa.c8 = "01011010" (0 to 1) (0 to 3)
-- CHECK-NEXT: t.vhd:203..220: error[DT0909]: a subaggregate enclosed in parentheses is neither an aggregate nor an array value, as a multidimensional array type has no type for its subarrays (LRM 9.3.3.3)
-- CHECK-NEXT: t.vhd:262..270: error[DT0909]: a subaggregate enclosed in parentheses is neither an aggregate nor an array value, as a multidimensional array type has no type for its subarrays (LRM 9.3.3.3)
-- CHECK-NEXT: t.vhd:272..284: error[DT0909]: a subaggregate enclosed in parentheses is neither an aggregate nor an array value, as a multidimensional array type has no type for its subarrays (LRM 9.3.3.3)
-- CHECK-NEXT: t.vhd:314..331: error[DT0909]: a subaggregate enclosed in parentheses is neither an aggregate nor an array value, as a multidimensional array type has no type for its subarrays (LRM 9.3.3.3)
-- CHECK-NEXT: t.vhd:338..360: error[DT0909]: a subaggregate enclosed in parentheses is neither an aggregate nor an array value, as a multidimensional array type has no type for its subarrays (LRM 9.3.3.3)
-- CHECK-NEXT: t.vhd:388..404: error[DT0909]: a subaggregate enclosed in parentheses is neither an aggregate nor an array value, as a multidimensional array type has no type for its subarrays (LRM 9.3.3.3)
-- CHECK-NEXT: t.vhd:390..396: error[DT0909]: a subaggregate enclosed in parentheses is neither an aggregate nor an array value, as a multidimensional array type has no type for its subarrays (LRM 9.3.3.3)
-- CHECK-NEXT: t.vhd:413..421: error[DT0909]: a subaggregate enclosed in parentheses is neither an aggregate nor an array value, as a multidimensional array type has no type for its subarrays (LRM 9.3.3.3)
-- CHECK-NEXT: t.vhd:447..464: error[DT0909]: a subaggregate enclosed in parentheses is neither an aggregate nor an array value, as a multidimensional array type has no type for its subarrays (LRM 9.3.3.3)
-- CHECK-NEXT: t.vhd:533..550: error[DT0909]: a subaggregate enclosed in parentheses is neither an aggregate nor an array value, as a multidimensional array type has no type for its subarrays (LRM 9.3.3.3)
-- CHECK-NEXT: t.vhd:583..592: error[DT0909]: a subaggregate enclosed in parentheses is neither an aggregate nor an array value, as a multidimensional array type has no type for its subarrays (LRM 9.3.3.3)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package sa is
  type m is array (0 to 1, 0 to 3) of bit;
  type cube is array (0 to 1, 0 to 1, 0 to 1) of character;
  type um is array (natural range <>, natural range <>) of bit;
  constant c1 : m := (((0 to 3 => '0')), (others => '1'));
  constant c2 : m := (("0101"), ((("1010"))));
  constant c3 : m := (0 => ((others => '1')), 1 => (('0', '1', '0', '1')));
  constant c4 : cube := (((("ab"), "cd")), ("ef", (("gh"))));
  constant c5 : m := (((others => '0')), others => (others => '1'));
  constant c7 : um(0 to 1, 0 to 3) := (((others => '0')), "1111");
  constant c8 : m := ((b"0101"), x"a");
end;
