-- R has no element Z (LRM 8.3); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 136..137 c : std.standard.integer
-- CHECK-NEXT: 141..144 g.z : error
-- CHECK-NEXT: 141..142 g : work.e(a).r
-- CHECK-NEXT: t.vhd:141..144: error[DT0316]: r has no element named z
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  type r is record
    a : integer;
  end record;
  signal g : r;
  signal c : integer;
begin
  c <= g.z;
end;
