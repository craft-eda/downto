-- A procedure of a package instance, and a procedure instance, have the
-- statements of the uninstantiated body (LRM 4.4, 4.9), and an instance is a
-- parent where its uninstantiated subprogram is (LRM 4.3): a process with a
-- sensitivity list calls neither when that body waits (LRM 11.3).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:471..483: error[DT0338]: procedure w contains a wait statement, which cannot be executed in a process with a sensitivity list (LRM 11.3)
-- CHECK-NEXT: t.vhd:535..537: error[DT0338]: procedure w, through procedure gw, contains a wait statement, which cannot be executed in a process with a sensitivity list (LRM 11.3)
-- FILE: t.vhd
package gp is
  generic (n : natural);
  procedure w;
end package gp;

package body gp is
  procedure w is
  begin
    wait for n * 1 ns;
  end procedure;
end package body gp;

package gp_i is new work.gp generic map (n => 1);

entity e is
end entity e;

architecture a of e is
  signal s : bit;

  procedure gw generic (n : natural) is
  begin
    wait for n * 1 ns;
  end procedure;

  procedure w is new gw generic map (n => 1);
begin
  p : process (s) is
  begin
    work.gp_i.w;
  end process p;

  q : process (s) is
  begin
    w;
  end process q;
end architecture a;
