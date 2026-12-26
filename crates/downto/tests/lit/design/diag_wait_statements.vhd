-- A wait statement on what is no signal, in a process with a sensitivity
-- list or not (LRM 10.2, 11.3), and a sensitivity list with such a name, are
-- unknown for the error (DS-12).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: unknown 0: what the statement does: error, DT0340 at t.vhd:{{[0-9.]+}}: v is a variable, not a signal: only signal names can appear in the sensitivity clause of a wait statement (LRM 10.2)
-- CHECK-NEXT: unknown 1: what the statement does: error, DT0340 at t.vhd:{{[0-9.]+}}: c is a constant, not a signal: only signal names can appear in the sensitivity clause of a wait statement (LRM 10.2)
-- CHECK-NEXT: unknown 2: what the statement does: error, DT0338 at t.vhd:{{[0-9.]+}}: a wait statement cannot appear in a process with a sensitivity list (LRM 11.3)
-- CHECK-NEXT: unknown 3: what the statement does: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch is not declared
-- CHECK-NEXT: unknown 4: what the process is sensitive to: error, DT0340 at t.vhd:{{[0-9.]+}}: c is a constant, not a signal: only signal names can appear in a process sensitivity list (LRM 11.3)
-- CHECK-NEXT: port clk : in type 0, unresolved at
-- CHECK-NEXT: constant c : type 0 = '1' at
-- CHECK-NEXT: process in block 0: process at
-- CHECK-NEXT: variable v : type 0 at
-- CHECK-NEXT: unknown 0
-- CHECK-NEXT: wait on clk'delayed(1000000 fs), clk'stable'transaction
-- CHECK-NEXT: unknown 1
-- CHECK-NEXT: wait until (v = '1') : type 3
-- CHECK-NEXT: process in block 0: process on list clk at
-- CHECK-NEXT: variable v : type 0 at
-- CHECK-NEXT: unknown 2
-- CHECK-NEXT: unknown 3
-- CHECK-NEXT: process in block 0: process on list unknown 4 at
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0340]: v is a variable, not a signal: only signal names can appear in the sensitivity clause of a wait statement (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0340]: c is a constant, not a signal: only signal names can appear in the sensitivity clause of a wait statement (LRM 10.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0338]: a wait statement cannot appear in a process with a sensitivity list (LRM 11.3)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0338]: a wait statement cannot appear in a process with a sensitivity list (LRM 11.3)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0340]: c is a constant, not a signal: only signal names can appear in a process sensitivity list (LRM 11.3)
-- FILE: t.vhd
entity top is
  port (clk : in bit);
end entity;
architecture rtl of top is
  constant c : bit := '1';
begin
  process
    variable v : bit;
  begin
    wait on clk, v;
    wait on clk'delayed(1 ns), clk'stable'transaction;
    wait on c;
    wait until v = '1';
  end process;
  process (clk)
    variable v : bit;
  begin
    wait on v;
    wait until nosuch;
  end process;
  process (clk, c)
  begin
  end process;
end architecture;
