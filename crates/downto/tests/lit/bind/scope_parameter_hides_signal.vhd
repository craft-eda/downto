-- A parameter hides an architecture homograph within the subprogram (LRM 12.3).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 60..63 bit -> std.standard.bit@type
-- CHECK-NEXT: 90..97 integer -> std.standard.integer@type
-- CHECK-NEXT: 114..115 x -> work.e(a).p.x@parameter
-- CHECK-NEXT: 119..120 x -> work.e(a).p.x@parameter
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal x : bit;
  procedure p (x : inout integer) is
  begin
    x := x + 1;
  end procedure;
begin
end architecture;
