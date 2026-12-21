-- An object of mode in cannot be updated (LRM 6.5.2): neither a port nor a
-- variable parameter of mode in is the actual of a parameter of mode out
-- or inout, whose association counts as an update. NVC 1.23.1 and GHDL
-- 6.1.0 reject all three calls.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:380..381: error[DT0336]: v is a variable parameter of mode in: it cannot be the actual for variable parameter x of mode inout, which updates it (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:482..483: error[DT0336]: i is a port of mode in: it cannot be the actual for signal parameter x of mode out, which updates it (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:513..514: error[DT0336]: i is a port of mode in: it cannot be the actual for signal parameter x of mode inout, which updates it (LRM 6.5.2)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  port (i : in bit);
end;
architecture a of e is
  procedure pulse (signal x : out bit) is
  begin
    x <= '1';
  end procedure;
  procedure flip (signal x : inout bit) is
  begin
    x <= not x;
  end procedure;
  procedure bump (variable x : inout integer) is
  begin
    x := x + 1;
  end procedure;
  procedure outer (variable v : in integer) is
  begin
    bump(v);
  end procedure;
begin
  -- A port of mode in passed to signal parameters that update it.
  pulse(i);
  process
  begin
    flip(i);
    wait;
  end process;
end;
