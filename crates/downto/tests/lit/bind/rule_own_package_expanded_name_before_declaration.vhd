-- Inside a package, an expanded name whose prefix is the package selects
-- only declarations that end before it (LRM 12.3): those declared later are
-- not visible there. NVC 1.23.1 and GHDL 6.1.0 both reject both names.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:30..31: error[DT0214]: n is not declared in package work.p
-- CHECK: e.vhd:37..38: error[DT0214]: r is not declared in package work.p
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant c : p.n := p.r;
  type n is (r, s);
end package;
