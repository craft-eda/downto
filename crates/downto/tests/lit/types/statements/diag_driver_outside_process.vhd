-- A procedure declared outside a process drives only its formal signal
-- parameters, and passes only those to an out or inout signal parameter
-- (LRM 10.5.2.2).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:172..183: error[DT0337]: irq is not a parameter: a procedure declared outside a process drives only its signal parameters (LRM 10.5.2.2)
-- CHECK-NEXT: t.vhd:355..367: error[DT0337]: busy is not a parameter: a procedure declared outside a process drives only its signal parameters (LRM 10.5.2.2)
-- CHECK-NEXT: t.vhd:385..389: error[DT0337]: busy is not a parameter: a procedure declared outside a process passes only its signal parameters to an out or inout signal parameter (LRM 10.5.2.2)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  signal irq : bit;
  procedure raise (signal s : out bit);
end package;
package body p is
  procedure raise (signal s : out bit) is
  begin
    s <= '1';
    irq <= '1';
  end procedure;
end package body;
entity e is
end;
architecture a of e is
  signal busy : bit;
  procedure mark (signal done : inout bit) is
  begin
    done <= '1';
    busy <= '1';
    work.p.raise(busy);
  end procedure;
begin
end;
