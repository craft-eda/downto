-- A name in a subprogram of a package body that elaboration does not call
-- is bound with the package, which the hierarchy uses (LRM 8.7, 14.2): a
-- fault of it is a warning, as the name is evaluated only during
-- simulation.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   _p0: process
-- CHECK-NEXT: t.vhd:115..152: warning[DT0467]: :top declares no object nothere (LRM 8.7); the name is evaluated only during simulation (in package @work.p)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  procedure poke;
end package;
package body p is
  procedure poke is
  begin
    report integer'image(<< constant .top.nothere : integer >>);
  end procedure;
end package body;
entity top is
end entity;
architecture rtl of top is
begin
  process
  begin
    work.p.poke;
    wait;
  end process;
end architecture;
