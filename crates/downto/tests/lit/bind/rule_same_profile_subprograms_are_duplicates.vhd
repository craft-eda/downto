-- Two subprogram declarations with the same designator and the same parameter
-- and result type profile are homographs, which one declarative region may not
-- contain (LRM 4.5.1, 12.3). Different profiles overload.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:67..68: error[DT0208]: f is already declared in this declarative region
-- CHECK: e.vhd:24..25: note: first declared here
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  function f (x : integer) return integer;
  function f (y : integer) return integer;
  function f (y : bit) return integer;
  function f (y : integer) return bit;
  procedure q (a : integer);
  procedure q (a : integer; b : integer);
end package;
