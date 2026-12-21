-- A pure function references no signal or variable declared outside it, a
-- shared one included, and calls no impure function (LRM 4.3). NVC 1.23.1
-- and GHDL 6.1.0 report one reference per function or per name.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:608..614: error[DT0342]: enable is a port declared outside this pure function, which cannot reference it (LRM 4.3)
-- CHECK-NEXT: t.vhd:671..676: error[DT0342]: armed is a signal declared outside this pure function, which cannot reference it (LRM 4.3)
-- CHECK-NEXT: t.vhd:681..685: error[DT0342]: gate is a signal declared outside this pure function, which cannot reference it (LRM 4.3)
-- CHECK-NEXT: t.vhd:690..692: error[DT0342]: g2 is a signal declared outside this pure function, which cannot reference it (LRM 4.3)
-- CHECK-NEXT: t.vhd:753..763: error[DT0342]: a pure function cannot call the impure function next_value (LRM 4.3)
-- CHECK-NEXT: t.vhd:824..828: error[DT0342]: hits is a shared variable declared outside this pure function, which cannot reference it (LRM 4.3)
-- CHECK-NEXT: t.vhd:890..893: error[DT0342]: a pure function cannot call the impure function now (LRM 4.3)
-- CHECK-NEXT: t.vhd:993..997: error[DT0342]: last is a variable declared outside this pure function, which cannot reference it (LRM 4.3)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  signal armed : bit;
  type counter is protected
    impure function get return integer;
  end protected;
end package;
package body p is
  type counter is protected body
    variable n : integer := 0;
    impure function get return integer is begin return n; end function;
  end protected body;
end package body;
use work.p.all;
entity e is
  port (enable : in bit);
end;
architecture a of e is
  signal gate : bit;
  alias g2 : bit is gate;
  shared variable hits : counter;
  impure function next_value return integer is begin return 0; end function;
  function f1 return bit is begin return enable; end function;
  function f2 return bit is begin return armed and gate and g2; end function;
  function f3 return integer is begin return next_value; end function;
  function f4 return integer is begin return hits.get; end function;
  function f5 return time is begin return now; end function;
begin
  process
    variable last : bit;
    function f6 return bit is begin return last; end function;
  begin
    wait;
  end process;
end;
