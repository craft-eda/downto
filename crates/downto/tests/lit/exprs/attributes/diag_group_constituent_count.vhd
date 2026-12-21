-- A group has one constituent per template entry without a box
-- (LRM 6.10). GHDL rejects it; NVC accepts it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: t.vhd:100..101: error[DT0332]: the group has 1 constituent, but its template takes 2
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  group pair is (signal, signal);
  signal s : bit;
  group g : pair (s);
begin
end;
