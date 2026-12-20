-- Two subprograms are homographs when their parameter and result base type
-- profiles are equal (LRM 4.5.1, 12.3): integer and its subtype natural, and
-- a subtype and an alias of integer, give the same profile, so the second
-- declaration of each pair is a duplicate in the region. A profile of other
-- base types overloads. NVC 1.23.1 and GHDL 6.1.0 both report both pairs.
-- RUN: not downto bind p.vhd 2>&1 | FileCheck %s
-- CHECK: p.vhd:132..133: error[DT0208]: f is already declared in this declarative region
-- CHECK-NEXT: p.vhd:89..90: note: first declared here
-- CHECK-NEXT: p.vhd:203..204: error[DT0208]: q is already declared in this declarative region
-- CHECK-NEXT: p.vhd:176..177: note: first declared here
-- CHECK-NOT: error
-- FILE: p.vhd
package p is
  subtype small is integer range 0 to 7;
  alias int is integer;
  function f (x : integer) return integer;
  function f (x : natural) return integer;
  procedure q (x : small);
  procedure q (x : int);
  function r (x : bit) return boolean;
end package;
