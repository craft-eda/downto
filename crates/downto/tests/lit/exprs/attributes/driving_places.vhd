-- 'DRIVING appears in a process, a concurrent statement, a subprogram in
-- a process, and with a formal prefix in any subprogram (LRM 16.2.4).
-- NVC accepts this; GHDL 6.1.0 rejects the formal prefix in procedure p.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 129..130 b : std.standard.boolean
-- CHECK-NEXT: 134..143 r'driving : std.standard.boolean attribute driving
-- CHECK-NEXT: 134..135 r : std.standard.bit
-- CHECK-NEXT: 182..183 t : std.standard.boolean
-- CHECK-NEXT: 187..196 q'driving : std.standard.boolean attribute driving
-- CHECK-NEXT: 187..188 q : std.standard.bit
-- CHECK-NEXT: 268..269 b : std.standard.boolean
-- CHECK-NEXT: 273..282 q'driving : std.standard.boolean attribute driving
-- CHECK-NEXT: 273..274 q : std.standard.bit
-- CHECK-NEXT: 331..332 v : std.standard.boolean
-- CHECK-NEXT: 336..345 q'driving : std.standard.boolean attribute driving
-- CHECK-NEXT: 336..337 q : std.standard.bit
-- CHECK-NEXT: 351..359 inner(v) : procedure via work.e(a).process#1.inner
-- CHECK-NEXT: 357..358 v : std.standard.boolean
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  port (q : out bit);
end;
architecture a of e is
  procedure p (signal r : out bit; b : out boolean) is
  begin
    b := r'driving;
  end;
  signal t : boolean;
begin
  t <= q'driving;
  process is
    procedure inner (b : out boolean) is
    begin
      b := q'driving;
    end;
    variable v : boolean;
  begin
    v := q'driving;
    inner(v);
    wait;
  end process;
end;
