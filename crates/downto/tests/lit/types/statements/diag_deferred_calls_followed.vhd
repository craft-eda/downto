-- A call typing defers, here for a protected method call among its
-- actuals, still calls the one procedure its name denotes, so the wait
-- rules follow it (LRM 10.2, 11.3): the procedure instance wi, directly
-- and through q, and the ordinary procedure ow. NVC 1.23.1 and GHDL 6.1.0
-- accept all three calls.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:739..750: error[DT0338]: procedure wi, through procedure gw, contains a wait statement, which cannot be executed in a process with a sensitivity list (LRM 11.3)
-- CHECK-NEXT: t.vhd:800..811: error[DT0338]: procedure ow contains a wait statement, which cannot be executed in a process with a sensitivity list (LRM 11.3)
-- CHECK-NEXT: t.vhd:861..863: error[DT0338]: procedure q, through procedure gw, contains a wait statement, which cannot be executed in a process with a sensitivity list (LRM 11.3)
-- CHECK-NOT: error
-- FILE: t.vhd
package pt is
  type counter is protected
    impure function get return integer;
  end protected;
end package;
package body pt is
  type counter is protected body
    variable v : integer := 0;
    impure function get return integer is begin return v; end;
  end protected body;
end package body;
use work.pt.all;
entity w2 is end;
architecture a of w2 is
  signal s : bit;
  procedure gw generic (n : natural) parameter (x : integer) is
  begin
    wait for n * 1 ns;
  end procedure;
  procedure wi is new gw generic map (n => 1);
  procedure ow(x : integer) is
  begin
    wait for 1 ns;
  end procedure;
  shared variable sv : counter;
  procedure q is
  begin
    wi(sv.get);
  end procedure;
begin
  p1 : process (s) is
  begin
    wi(sv.get);
  end process;
  p3 : process (s) is
  begin
    ow(sv.get);
  end process;
  p2 : process (s) is
  begin
    q;
  end process;
end;
