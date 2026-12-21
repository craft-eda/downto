-- No visible F accepts a BOOLEAN actual (LRM 12.5); both reference tools
-- reject the call.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 97..98 x : std.standard.integer
-- CHECK-NEXT: 131..138 f(true) : error
-- CHECK-NEXT: 133..137 true : std.standard.boolean via std.standard.true
-- CHECK-NEXT: t.vhd:131..138: error[DT0315]: no visible function f accepts boolean
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  function f(x : integer) return integer is begin return x; end;
  constant c : integer := f(true);
begin
end;
