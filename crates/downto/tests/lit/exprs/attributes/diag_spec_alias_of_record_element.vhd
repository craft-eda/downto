-- The alias in an attribute specification denotes an entire object, not
-- a record element (LRM 7.2). GHDL rejects it; NVC accepts it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 160..163 r.f : std.standard.bit element f
-- CHECK-NEXT: 160..161 r : work.e(a).r_t
-- CHECK-NEXT: 199..200 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: t.vhd:177..180: error[DT0331]: alias rf denotes an element or slice of an object; an attribute specification must name an entire object
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  type r_t is record
    f : bit;
    g : bit;
  end record;
  attribute pin : integer;
  signal r : r_t;
  alias rf is r.f;
  attribute pin of rf : signal is 1;
begin
end;
