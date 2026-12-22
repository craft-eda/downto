-- Under --strict the subaggregates and string and bit string literals of
-- multidimensional aggregates written without parentheses are accepted
-- (LRM 9.3.3.3), as is a parenthesised value of a one-dimensional array.
-- RUN: downto eval --strict t.vhd 2>&1 | FileCheck %s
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
-- CHECK-NEXT:   constant work.sa.c9 = "0110" (0 to 3)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package sa is
  type m is array (0 to 1, 0 to 3) of bit;
  type cube is array (0 to 1, 0 to 1, 0 to 1) of character;
  type um is array (natural range <>, natural range <>) of bit;
  constant c1 : m := ((0 to 3 => '0'), (others => '1'));
  constant c2 : m := ("0101", "1010");
  constant c3 : m := (0 => (others => '1'), 1 => ('0', '1', '0', '1'));
  constant c4 : cube := (("ab", "cd"), ("ef", "gh"));
  constant c5 : m := ((others => '0'), others => (others => '1'));
  constant c7 : um(0 to 1, 0 to 3) := ((others => '0'), "1111");
  constant c8 : m := (b"0101", x"a");
  constant c9 : bit_vector(0 to 3) := ("01" & "10");
end;
