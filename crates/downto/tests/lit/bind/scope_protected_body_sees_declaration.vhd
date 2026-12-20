-- A protected type body extends the region of its protected type declaration
-- (LRM 12.1), so methods declared there are visible before their bodies.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.p package e.vhd
-- CHECK-NEXT: 91..98 integer -> std.standard.integer@type
-- CHECK-NEXT: work.p package body e.vhd
-- CHECK-NEXT: 198..205 integer -> std.standard.integer@type
-- CHECK-NEXT: 249..250 n -> work.p(body).counter.n@variable
-- CHECK-NEXT: 254..257 get -> work.p.counter.get@function
-- CHECK-NEXT: 313..320 integer -> std.standard.integer@type
-- CHECK-NEXT: 347..348 n -> work.p(body).counter.n@variable
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p is
  type counter is protected
    procedure inc;
    impure function get return integer;
  end protected;
end package;
package body p is
  type counter is protected body
    variable n : integer := 0;
    procedure inc is
    begin
      n := get + 1;
    end procedure;
    impure function get return integer is
    begin
      return n;
    end function;
  end protected body;
end package body;
