-- Subprograms with different parameter profiles are not homographs (LRM 12.3),
-- so an inner overload does not hide the outer one: both are candidates.
-- RUN: downto bind --candidates e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 65..72 integer -> std.standard.integer@type
-- CHECK-NEXT: 81..88 integer -> std.standard.integer@type
-- CHECK-NEXT: 111..112 x -> work.e(a).f.x@parameter
-- CHECK-NEXT: 166..169 bit -> std.standard.bit@type
-- CHECK-NEXT: 178..185 integer -> std.standard.integer@type
-- CHECK-NEXT: 250..257 integer -> std.standard.integer@type
-- CHECK-NEXT: 261..262 f -> overloaded(2)
-- CHECK-NEXT: work.e(a).f@function
-- CHECK-NEXT: work.e(a).process#1.f@function
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  function f (x : integer) return integer is
  begin
    return x;
  end function;
begin
  process
    function f (x : bit) return integer is
    begin
      return 0;
    end function;
    variable v : integer := f(1);
  begin
    wait;
  end process;
end architecture;
