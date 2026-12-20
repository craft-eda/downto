-- Two parameterless functions differ only in result type; the context
-- selects one (LRM 12.5), also as an operand of an operator.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 84..85 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 136..140 true : std.standard.boolean via std.standard.true
-- CHECK-NEXT: 173..174 f : std.standard.boolean via work.e(a).f[2]
-- CHECK-NEXT: 202..207 f + 1 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 202..203 f : std.standard.integer via work.e(a).f[1]
-- CHECK-NEXT: 206..207 1 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  function f return integer is begin return 1; end;
  function f return boolean is begin return true; end;
  constant c : boolean := f;
  constant d : integer := f + 1;
begin
end;
