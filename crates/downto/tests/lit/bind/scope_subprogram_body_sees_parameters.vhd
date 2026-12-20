-- A subprogram's parameters are declared in the subprogram's declarative region
-- (LRM 12.1) and are visible in its declarative part and statements.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 65..72 integer -> std.standard.integer@type
-- CHECK-NEXT: 81..88 integer -> std.standard.integer@type
-- CHECK-NEXT: 109..116 integer -> std.standard.integer@type
-- CHECK-NEXT: 120..121 x -> work.e(a).f.x@parameter
-- CHECK-NEXT: 142..143 y -> work.e(a).f.y@variable
-- CHECK-NEXT: 146..147 x -> work.e(a).f.x@parameter
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  function f (x : integer) return integer is
    variable y : integer := x;
  begin
    return y + x;
  end function;
begin
end architecture;
