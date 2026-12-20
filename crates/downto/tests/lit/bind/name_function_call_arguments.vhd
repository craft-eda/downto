-- A function call may be indexed (LRM 8.4); the names in its actual
-- parameters resolve, while a formal designator in a named association
-- waits for overload resolution (LRM 4.6, 6.5.7.1).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 64..71 integer -> std.standard.integer@type
-- CHECK-NEXT: 80..90 bit_vector -> std.standard.bit_vector@type
-- CHECK-NEXT: 119..120 n -> work.e(a).f.n@parameter
-- CHECK-NEXT: 124..127 '1' -> overloaded(2)
-- CHECK-NEXT: 159..162 bit -> std.standard.bit@type
-- CHECK-NEXT: 177..184 integer -> std.standard.integer@type
-- CHECK-NEXT: 194..195 b -> work.e(a).b@signal
-- CHECK-NEXT: 199..200 f -> work.e(a).f@function
-- CHECK-NEXT: 201..202 n -> formal
-- CHECK-NEXT: 206..207 i -> work.e(a).i@signal
-- CHECK-NEXT: 215..216 b -> work.e(a).b@signal
-- CHECK-NEXT: 220..221 f -> work.e(a).f@function
-- CHECK-NEXT: 222..223 i -> work.e(a).i@signal
-- CHECK-NEXT: 225..226 i -> work.e(a).i@signal
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  function f(n : integer) return bit_vector is
  begin
    return (0 to n => '1');
  end function;
  signal b : bit;
  signal i : integer;
begin
  b <= f(n => i)(0);
  b <= f(i)(i);
end architecture;
