-- What an alias in error denotes is not known: only the alias is reported, and
-- no type mark that selects from it or from an alias of it.
-- RUN: not downto bind p.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: error[DT0206]: nothing is not declared
-- CHECK-NOT: error
-- FILE: p.vhd
package p is
  alias bad is nothing.at_all;
  alias again is bad;
  signal s : bad.z;
  signal t : again.z;
  signal u : again.y.z;
end package;
