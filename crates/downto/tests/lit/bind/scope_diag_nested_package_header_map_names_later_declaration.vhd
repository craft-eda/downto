-- A declaration of a nested package's declarative part is not yet in
-- scope in the generic map of its header, which precedes it (LRM 4.7,
-- 12.2), as for a library package. NVC 1.23.1 and GHDL 6.1.0 both reject
-- the design.
-- RUN: not downto bind p.vhd 2>&1 | FileCheck %s
-- CHECK: 77..82 later -> unresolved
-- CHECK: p.vhd:77..82: error[DT0213]: later is used before its declaration
-- CHECK-NOT: error
-- FILE: p.vhd
package p is
  package n is
    generic (a : integer);
    generic map (a => later);
    constant later : integer := 2;
  end package n;
end package;
