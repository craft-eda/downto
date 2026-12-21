-- 'DRIVING is only available in processes, concurrent statements and
-- subprograms (LRM 16.2.4). GHDL rejects it; NVC accepts it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 88..97 q'driving : error
-- CHECK-NEXT: t.vhd:88..97: error[DT0330]: attribute 'driving is available only within a process, a concurrent statement or a subprogram
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  port (q : out bit);
end;
architecture a of e is
  constant c : boolean := q'driving;
begin
end;
