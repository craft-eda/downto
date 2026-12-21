-- A group constituent is of the entity class of its template entry
-- (LRM 6.10). GHDL rejects it; NVC accepts it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 114..117 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: t.vhd:127..128: error[DT0332]: group constituent 2 denotes constant k, but its template takes a named entity of class signal
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  group pair is (signal, signal);
  signal s : bit;
  constant k : bit := '0';
  group g : pair (s, k);
begin
end;
