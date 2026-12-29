-- A generic type of a subprogram that a homograph hides is not visible in the
-- signature of an instantiation (LRM 12.3 r, 12.4 a), and a name that denotes
-- only an ordinary subprogram there cannot be instantiated (4.4).
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error[
-- CHECK: error[DT0206]: s is not declared
-- CHECK: error[DT0354]: f is not an uninstantiated subprogram (LRM 4.2.1, 4.4)
-- CHECK-NOT: error[
-- FILE: t.vhd
package p is
  function f generic (type t) parameter (x : bit) return integer;
  function k generic (type s) parameter (x : bit) return integer;
end package;
use work.p.all;
package lost is
  function k (x : bit) return integer;
  function k generic (n : integer) parameter (x : integer) return integer;
  function g is new k [s return integer] generic map (3);
end package;
use work.p.all;
package hidden_only is
  function f (x : bit) return integer;
  function g is new f generic map (integer);
end package;
