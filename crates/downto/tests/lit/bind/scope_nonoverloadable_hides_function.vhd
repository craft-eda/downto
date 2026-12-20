-- A constant and a function with the same designator are homographs because at
-- most one is overloadable (LRM 12.3); the inner declaration hides the outer.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 67..74 integer -> std.standard.integer@type
-- CHECK-NEXT: 131..138 integer -> std.standard.integer@type
-- CHECK-NEXT: 178..185 integer -> std.standard.integer@type
-- CHECK-NEXT: 214..221 integer -> std.standard.integer@type
-- CHECK-NEXT: 286..293 integer -> std.standard.integer@type
-- CHECK-NEXT: 297..298 f -> work.e(a).process#1.f@constant
-- CHECK-NEXT: 301..302 g -> work.e(a).process#1.g@function
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  function f return integer is
  begin
    return 1;
  end function;
  constant g : integer := 2;
begin
  process
    constant f : integer := 3;
    function g return integer is
    begin
      return 4;
    end function;
    variable v : integer := f + g;
  begin
    wait;
  end process;
end architecture;
