-- A declaration of a package's declarative part is not yet in scope in the
-- generic map of the package header, which precedes it (LRM 4.7, 12.2).
-- NVC 1.23.1 and GHDL 6.1.0 both reject the design.
-- RUN: not downto bind p.vhd 2>&1 | FileCheck %s
-- CHECK: 58..59 z -> unresolved
-- CHECK: p.vhd:58..59: error[DT0213]: z is used before its declaration
-- FILE: p.vhd
package p is
  generic (n : integer);
  generic map (n => z);
  constant z : integer := 7;
end package;
