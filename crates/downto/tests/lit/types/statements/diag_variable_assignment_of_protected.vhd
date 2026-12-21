-- A variable assignment does not assign a variable of a protected type
-- (LRM 10.6.2.1). NVC 1.23.1 rejects it; GHDL 6.1.0 accepts it.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:379..386: error[DT0335]: x is of protected type counter: a variable assignment cannot assign it (LRM 10.6.2.1)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type counter is protected
    procedure inc;
  end protected;
end package;
package body p is
  type counter is protected body
    variable n : natural := 0;
    procedure inc is begin n := n + 1; end procedure;
  end protected body;
end package body;
use work.p.all;
entity e is
end;
architecture a of e is
begin
  process
    variable x, y : counter;
  begin
    x := y;
    wait;
  end process;
end;
