-- A sensitivity list names signals that may be read (LRM 10.2, 11.3): not
-- a constant, generic, type, function call, value attribute or variable,
-- nor a port of mode linkage or a signal parameter of mode out (LRM
-- 6.5.2).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:291..292: error[DT0340]: o is a signal parameter of mode out, which cannot be read: it cannot appear in the sensitivity clause of a wait statement (LRM 10.2)
-- CHECK-NEXT: t.vhd:333..334: error[DT0340]: c is a constant, not a signal: only signal names can appear in a process sensitivity list (LRM 11.3)
-- CHECK-NEXT: t.vhd:336..337: error[DT0340]: g is a generic, not a signal: only signal names can appear in a process sensitivity list (LRM 11.3)
-- CHECK-NEXT: t.vhd:339..344: error[DT0340]: only signal names can appear in a process sensitivity list (LRM 11.3)
-- CHECK-NEXT: t.vhd:346..352: error[DT0340]: only signal names can appear in a process sensitivity list (LRM 11.3)
-- CHECK-NEXT: t.vhd:354..363: error[DT0340]: only signal names can appear in a process sensitivity list (LRM 11.3)
-- CHECK-NEXT: t.vhd:365..366: error[DT0340]: l is a port of mode linkage, which cannot be read: it cannot appear in a process sensitivity list (LRM 11.3)
-- CHECK-NEXT: t.vhd:443..444: error[DT0340]: v is a variable, not a signal: only signal names can appear in the sensitivity clause of a wait statement (LRM 10.2)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  generic (g : natural := 1);
  port (clk : in bit; l : linkage bit);
end;
architecture a of e is
  constant c : bit := '0';
  type state is (idle, run);
  function f (b : bit) return bit is begin return b; end function;
  procedure q (signal o : out bit) is
  begin
    wait on o;
  end procedure;
begin
  process (clk, c, g, state, f(clk), clk'event, l)
  begin
  end process;
  process
    variable v : bit;
  begin
    wait on v, clk;
  end process;
end;
