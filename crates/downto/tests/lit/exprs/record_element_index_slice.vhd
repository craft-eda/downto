-- Selected names denote record elements (LRM 8.3), indexed names and
-- slices their array elements and parts (LRM 8.4, 8.5).
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 95..101 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 95..96 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 100..101 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 198..204 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 198..199 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 203..204 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 215..216 c : std.standard.integer
-- CHECK-NEXT: 220..223 g.a : std.standard.integer element a
-- CHECK-NEXT: 220..221 g : work.e(a).r
-- CHECK-NEXT: 227..228 d : std.standard.bit
-- CHECK-NEXT: 232..238 g.b(1) : std.standard.bit index
-- CHECK-NEXT: 232..235 g.b : std.standard.bit_vector element b
-- CHECK-NEXT: 232..233 g : work.e(a).r
-- CHECK-NEXT: 236..237 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 242..243 v : std.standard.bit_vector
-- CHECK-NEXT: 247..258 g.b(0 to 1) : std.standard.bit_vector slice
-- CHECK-NEXT: 247..250 g.b : std.standard.bit_vector element b
-- CHECK-NEXT: 247..248 g : work.e(a).r
-- CHECK-NEXT: 251..257 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 251..252 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 256..257 1 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  type r is record
    a : integer;
    b : bit_vector(0 to 3);
  end record;
  signal g : r;
  signal c : integer;
  signal d : bit;
  signal v : bit_vector(0 to 1);
begin
  c <= g.a;
  d <= g.b(1);
  v <= g.b(0 to 1);
end;
