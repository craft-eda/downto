-- A use clause in a package declaration extends into its package body,
-- whose declarative region continues that of the package (LRM 12.1, 12.4).
-- RUN: downto bind --unit work.q e.vhd | FileCheck %s
-- CHECK: work.q package e.vhd
-- CHECK: 106..107 c -> work.p.c@constant
-- CHECK: work.q package body e.vhd
-- CHECK: 162..163 c -> work.p.c@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p is
  constant c : bit := '1';
end package;
package q is
  use work.p.all;
  constant d : bit := c;
end package;
package body q is
  constant k : bit := c;
end package body;
