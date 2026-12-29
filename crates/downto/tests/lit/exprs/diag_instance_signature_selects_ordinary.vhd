-- A signature that selects an ordinary or generic-mapped subprogram of a
-- name that also denotes an uninstantiated one is still an error (LRM 4.4).
-- An outer type means itself where no uninstantiated subprogram of the name
-- has a generic type of its name (LRM 12.3 r).
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error[
-- CHECK: error[DT0354]: f is not an uninstantiated subprogram (LRM 4.2.1, 4.4)
-- CHECK-NEXT: error[DT0354]: f is not an uninstantiated subprogram (LRM 4.2.1, 4.4)
-- CHECK-NEXT: error[DT0354]: f is not an uninstantiated subprogram (LRM 4.2.1, 4.4)
-- CHECK-NEXT: error[DT0206]: s is not declared
-- CHECK-NOT: error[
-- FILE: t.vhd
package u is
  type t is (a, b);
  function f generic (type v) parameter (x : v) return integer;
  function f (x : t) return integer;
  function f (x : bit) return integer;
  function f generic (type s) generic map (s => character) parameter (x : s) return integer;
  function of_outer is new f [t return integer] generic map (bit);
  function of_bit is new f [bit return integer] generic map (bit);
  function of_mapped is new f [character return integer] generic map (bit);
  function right is new f [v return integer] generic map (bit);
  function mapped_type is new f [s return integer] generic map (bit);
end package;
