-- A context clause applies only to the design unit it precedes (LRM 13.1,
-- 13.4); a later unit in the same file does not inherit it.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.d entity e.vhd
-- CHECK: 100..101 c -> work.p.c@constant
-- CHECK: work.e entity e.vhd
-- CHECK: 147..148 c -> unresolved
-- CHECK: e.vhd:147..148: error[DT0206]: c is not declared
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant c : bit := '1';
end package;
use work.p.all;
entity d is
  port (x : bit := c);
end entity;
entity e is
  port (x : bit := c);
end entity;
