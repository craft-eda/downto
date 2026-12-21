-- No alias denotes a generate parameter (LRM 6.6.1). GHDL rejects it;
-- NVC accepts it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 61..67 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 61..62 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 66..67 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 93..94 k : std.standard.integer
-- CHECK-NEXT: t.vhd:87..89: error[DT0333]: an alias cannot denote a generate parameter
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
begin
  g : for k in 0 to 1 generate
    alias ak is k;
  begin
  end generate;
end;
