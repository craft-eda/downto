-- An entity and its architecture form one declarative region (LRM 12.1):
-- an architecture function overloads the entity's function of another
-- profile, and neither hides the other.
-- RUN: downto types --unit work.e --overloads f t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: function work.e.f : [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: parameter work.e.f.x : std.standard.integer
-- CHECK-NEXT: overloads f in work.e.f
-- CHECK-NEXT: visible work.e.f [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: overloads f
-- CHECK-NEXT: visible work.e.f [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: function work.e(a).f : [std.standard.bit return std.standard.integer]
-- CHECK-NEXT: parameter work.e(a).f.x : std.standard.bit
-- CHECK-NEXT: constant work.e(a).c : std.standard.integer
-- CHECK-NEXT: overloads f in work.e(a).f
-- CHECK-NEXT: visible work.e(a).f [std.standard.bit return std.standard.integer]
-- CHECK-NEXT: visible work.e.f [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: overloads f
-- CHECK-NEXT: visible work.e(a).f [std.standard.bit return std.standard.integer]
-- CHECK-NEXT: visible work.e.f [std.standard.integer return std.standard.integer]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  function f(x : integer) return integer is begin return x; end function;
end;
architecture a of e is
  function f(x : bit) return integer is begin return 0; end function;
  constant c : integer := f(1) + f('1');
begin
end;
