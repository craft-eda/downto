-- A subprogram is visible within its own body (LRM 12.3), so recursive calls
-- resolve; parameters bind to the body's own interface list.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.p package e.vhd
-- CHECK-NEXT: 34..41 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 50..57 natural -> std.standard.natural@subtype
-- CHECK-NEXT: work.p package body e.vhd
-- CHECK-NEXT: 111..118 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 127..134 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 153..154 n -> work.p(body).fact.n@parameter
-- CHECK-NEXT: 203..204 n -> work.p(body).fact.n@parameter
-- CHECK-NEXT: 207..211 fact -> work.p.fact@function
-- CHECK-NEXT: 212..213 n -> work.p(body).fact.n@parameter
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p is
  function fact (n : natural) return natural;
end package;
package body p is
  function fact (n : natural) return natural is
  begin
    if n = 0 then
      return 1;
    end if;
    return n * fact(n - 1);
  end function;
end package body;
