-- Two context declarations that reference each other form a context
-- reference cycle (LRM 13.4), which the unit index reports once. A reference
-- that reaches back to the context being expanded makes nothing visible, so
-- a unit referencing one of them sees its own use clauses and nothing from
-- the other; the names the other might have made visible are not reported
-- again, nor is the cycle reported a second time as a dependency cycle.
-- NVC 1.23.1 and GHDL 6.1.0 both reject the cycle.
-- RUN: not downto bind c=ctx.vhd u.vhd 2>&1 | FileCheck %s
-- CHECK: c.a context
-- CHECK-NEXT: ieee -> ieee@library
-- CHECK-NEXT: std_logic_1164 -> ieee.std_logic_1164@package
-- CHECK: c.b context
-- CHECK-NEXT: ieee -> ieee@library
-- CHECK-NEXT: numeric_std -> ieee.numeric_std@package
-- CHECK: work.u entity
-- CHECK: std_logic -> ieee.std_logic_1164.std_logic@subtype
-- CHECK-NEXT: unsigned -> unresolved
-- CHECK: ctx.vhd:85..86: error[DT0210]: context reference cycle: c.a -> c.b -> c.a
-- CHECK-NOT: error
-- FILE: ctx.vhd
context a is
  library ieee;
  use ieee.std_logic_1164.all;
  library c;
  context c.b;
end context;
context b is
  library ieee;
  use ieee.numeric_std.all;
  library c;
  context c.a;
end context;
-- FILE: u.vhd
library c;
context c.a;
entity u is
  port (x : std_logic; y : unsigned(1 downto 0));
end;
