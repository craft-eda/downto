-- An interface object of mode in is not updated by a signal or variable
-- assignment, one of mode linkage only through an association (LRM
-- 6.5.2); a force of mode out does not target a port of mode in (LRM
-- 10.5.2.1). GHDL 6.1.0 does not parse a force mode.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:152..159: error[DT0336]: x is a variable parameter of mode in: it cannot be updated by a variable assignment (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:164..173: error[DT0336]: y is a signal parameter of mode in: it cannot be updated by a signal assignment (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:219..228: error[DT0336]: i is a port of mode in: it cannot be updated by a signal assignment (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:233..242: error[DT0336]: l is a port of mode linkage: it cannot be updated by a signal assignment (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:247..266: error[DT0336]: i is a port of mode in: it cannot take a force of mode out (LRM 10.5.2.1)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  port (i : in bit; l : linkage bit);
end;
architecture a of e is
  procedure p (variable x : in integer; signal y : in bit) is
  begin
    x := 1;
    y <= '1';
  end procedure;
begin
  process
  begin
    i <= '1';
    l <= '1';
    i <= force out '1';
    wait;
  end process;
end;
