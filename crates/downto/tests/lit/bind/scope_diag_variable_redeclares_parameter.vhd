-- Parameters and the subprogram's declarative part share one region (LRM 12.1),
-- so a variable named like a parameter is a duplicate.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 65..72 integer -> std.standard.integer@type
-- CHECK-NEXT: 81..88 integer -> std.standard.integer@type
-- CHECK-NEXT: 109..116 integer -> std.standard.integer@type
-- CHECK-NEXT: 137..138 x -> work.e(a).f.x@variable
-- CHECK-NEXT: e.vhd:105..106: error[DT0208]: x is already declared in this declarative region
-- CHECK-NEXT: e.vhd:61..62: note: first declared here
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  function f (x : integer) return integer is
    variable x : integer;
  begin
    return x;
  end function;
begin
end architecture;
