-- No wait statement in a subprogram of a protected type body or in a
-- function, and none in a process with a sensitivity list, also through a
-- procedure it calls (LRM 10.2, 11.3). GHDL 6.1.0 accepts the wait in the
-- protected type body; NVC 1.23.1 accepts the call of the waiting
-- procedure in the process with sensitivity list all.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:160..174: error[DT0338]: a wait statement cannot appear in a subprogram declared within a protected type body (LRM 10.2)
-- CHECK-NEXT: t.vhd:334..348: error[DT0338]: a wait statement cannot appear in a function (LRM 10.2)
-- CHECK-NEXT: t.vhd:476..483: error[DT0338]: procedure settle contains a wait statement, which cannot be executed in a function (LRM 10.2)
-- CHECK-NEXT: t.vhd:548..567: error[DT0338]: a wait statement cannot appear in a process with a sensitivity list (LRM 11.3)
-- CHECK-NEXT: t.vhd:611..618: error[DT0338]: procedure settle contains a wait statement, which cannot be executed in a process with a sensitivity list (LRM 11.3)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type t is protected
    procedure pause;
  end protected;
end package;
package body p is
  type t is protected body
    procedure pause is begin wait for 1 ns; end procedure;
  end protected body;
end package body;
entity e is
end;
architecture a of e is
  signal s : bit;
  impure function f return bit is
  begin
    wait for 1 ns;
    return s;
  end function;
  procedure settle is begin wait for 1 ns; end procedure;
  function g return bit is
  begin
    settle;
    return '0';
  end function;
begin
  process (s)
  begin
    wait until s = '1';
  end process;
  process (all)
  begin
    settle;
  end process;
  process
  begin
    settle;
    wait;
  end process;
end;
