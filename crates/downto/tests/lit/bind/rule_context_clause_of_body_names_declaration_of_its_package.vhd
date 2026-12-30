-- A package is analysed before its body (LRM 13.5 b), and the context
-- clause of the body stands outside the package (LRM 12.1, 13.1). So a use
-- clause there may name a declaration of the package like one of any other
-- package (LRM 12.3 f, 12.4). In the body it adds nothing: a declaration is
-- no homograph of itself (LRM 12.3), and the names stay unambiguous.
-- RUN: downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package body e.vhd
-- CHECK: k -> work.p.k@constant
-- CHECK: t -> work.p.t@type
-- CHECK: b -> work.p.b@literal
-- CHECK: f -> work.p.f@function
-- CHECK: "+" -> work.p."+"@function
-- CHECK: k -> work.p.k@constant
-- CHECK: t -> work.p.t@type
-- CHECK: a -> work.p.a@literal
-- CHECK: b -> work.p.b@literal
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant k : integer := 1;
  type t is (a, b);
  function f (x : bit) return integer;
  function "+" (l, r : t) return t;
end package;
use work.p.k, work.p.t, work.p.b, work.p.f, work.p."+";
package body p is
  constant c : integer := k;
  constant d : t := a + b;
  function f (x : bit) return integer is
  begin
    return 2;
  end function;
  function "+" (l, r : t) return t is
  begin
    return l;
  end function;
end package body;
