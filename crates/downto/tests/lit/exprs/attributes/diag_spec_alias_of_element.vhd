-- The alias in an attribute specification denotes an entire object
-- (LRM 7.2). GHDL rejects it; NVC accepts it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 91..101 3 downto 0 : std.standard.integer range
-- CHECK-NEXT: 91..92 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 100..101 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 118..122 s(0) : std.standard.bit index
-- CHECK-NEXT: 118..119 s : std.standard.bit_vector
-- CHECK-NEXT: 120..121 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 158..159 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: t.vhd:136..139: error[DT0331]: alias el denotes an element or slice of an object; an attribute specification must name an entire object
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  attribute lat : integer;
  signal s : bit_vector(3 downto 0);
  alias el is s(0);
  attribute lat of el : signal is 1;
begin
end;
