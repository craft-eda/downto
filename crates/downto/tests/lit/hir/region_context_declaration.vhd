-- A context declaration lists its library, use and context reference items.
-- RUN: downto hir c.vhd | FileCheck %s
-- CHECK: work.c context c.vhd
-- CHECK-NEXT: 0 library ieee
-- CHECK-NEXT: 1 use ieee.std_logic_1164.all
-- CHECK-NEXT: 2 context work.base
-- CHECK-NOT: {{[a-z]}}
-- FILE: c.vhd
context c is
  library ieee;
  use ieee.std_logic_1164.all;
  context work.base;
end context;
