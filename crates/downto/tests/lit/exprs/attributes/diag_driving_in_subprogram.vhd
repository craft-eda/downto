-- In a subprogram outside a process, the prefix of 'DRIVING is a formal
-- parameter (LRM 16.2.4). GHDL rejects it; NVC accepts it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 109..110 b : std.standard.boolean
-- CHECK-NEXT: 114..123 q'driving : error
-- CHECK-NEXT: t.vhd:114..123: error[DT0330]: in a subprogram outside a process, the prefix of 'driving must be a formal parameter
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  port (q : out bit);
end;
architecture a of e is
  procedure p (b : out boolean) is
  begin
    b := q'driving;
  end;
begin
end;
