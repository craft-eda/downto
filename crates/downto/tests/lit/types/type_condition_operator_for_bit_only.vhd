-- The condition operator ?? is predefined for BIT alone (LRM 9.2.9, 16.3):
-- the aliases bring it for BIT and not for BOOLEAN, which a condition
-- uses as it is.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: alias work.p.b : type std.standard.bit
-- CHECK-NEXT: brings '0' '1' "=" "/=" "<" "<=" ">" ">=" minimum maximum to_string "and" "or" "nand" "nor" "xor" "xnor" "not" "?=" "?/=" "?<" "?<=" "?>" "?>=" "??" rising_edge falling_edge
-- CHECK-NEXT: alias work.p.t : type std.standard.boolean
-- CHECK-NEXT: brings false true "=" "/=" "<" "<=" ">" ">=" minimum maximum to_string "and" "or" "nand" "nor" "xor" "xnor" "not" rising_edge falling_edge
-- CHECK-NEXT: constant work.p.c : std.standard.boolean
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  alias b is bit;
  alias t is boolean;
  constant c : boolean := ?? '1';
end;
