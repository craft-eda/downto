-- A subprogram declaration and its body are one declarative region (LRM 12.1
-- c), so within the body the name of the subprogram selects what the body
-- declares, its parameters included (LRM 8.3, 12.3), and a use clause takes a
-- package from it (LRM 12.4). Of two overloads the one around the place is
-- the prefix.
-- RUN: downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package body e.vhd
-- CHECK: g -> overloaded(2)
-- CHECK-NEXT: local -> work.p(body).g[2].local@package
-- CHECK-NEXT: k -> work.p(body).g[2].local.k@constant
-- CHECK: g -> overloaded(2)
-- CHECK-NEXT: x -> work.p(body).g[2].x@parameter
-- CHECK: g -> overloaded(2)
-- CHECK-NEXT: v -> work.p(body).g[2].v@constant
-- CHECK-NOT: unresolved
-- CHECK-NOT: deferred
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  function g (x : bit) return integer;
  function g (x : integer) return integer;
end package;
package body p is
  function g (x : bit) return integer is
  begin
    return 1;
  end function;
  function g (x : integer) return integer is
    package local is
      constant k : integer := 3;
    end package;
    use g.local.k;
    constant v : integer := k;
  begin
    return g.x + g.v;
  end function;
end package body;
