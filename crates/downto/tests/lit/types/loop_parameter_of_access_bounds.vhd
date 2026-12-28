-- An array attribute of an access value is that of the object it designates (LRM 8.1,
-- 16.2.3), so the bounds of these discrete ranges are of the index type of the array,
-- and not of the access type. What the range of a dereference or call is of is for
-- expression typing to say.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: type work.top(rtl).process#1.of_bounds : array (h'low to h'high : work.top(rtl).color) of std.standard.bit
-- CHECK: loop-parameter work.top(rtl).process#1.loop.a : std.standard.integer
-- CHECK: loop-parameter work.top(rtl).process#1.loop.b : std.standard.integer
-- CHECK: loop-parameter work.top(rtl).process#1.loop.c : std.standard.integer
-- CHECK: loop-parameter work.top(rtl).process#1.loop.d : work.top(rtl).color
-- CHECK: loop-parameter work.top(rtl).process#1.loop.e : std.standard.integer
-- CHECK: loop-parameter work.top(rtl).process#1.loop.f : untyped (needs-expression-typing)
-- CHECK: loop-parameter work.top(rtl).process#1.loop.g : untyped (needs-expression-typing)
-- CHECK-NOT: error
-- CHECK-NOT: DT0600
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type color is (red, green, blue);
  type vec is array (natural range <>) of bit;
  type hues is array (color range <>) of bit;
  type vec_ptr is access vec;
  type hues_ptr is access hues;
  type rec is record v : vec_ptr; end record;
begin
  process
    variable p : vec_ptr;
    variable h : hues_ptr;
    variable r : rec;
    type of_bounds is array (h'low to h'high) of bit;
  begin
    for a in p'low to p'high loop end loop;
    for b in p'right downto p'left loop end loop;
    for c in 0 to p'high loop end loop;
    for d in h'left to h'right loop end loop;
    for e in r.v'low to r.v'high loop end loop;
    for f in p.all'low to p.all'high loop end loop;
    for g in p.all'range loop end loop;
    wait;
  end process;
end architecture;
