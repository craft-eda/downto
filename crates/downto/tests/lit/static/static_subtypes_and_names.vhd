-- A subtype whose range needs a TIME literal is globally static, and so are
-- its bounds read from another unit (LRM 9.4.3 a). The simple name of a
-- design unit is globally static (LRM 9.4.3 j). A generic whose index
-- range is open takes it from its actual, so its class is not known here.
-- RUN: downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: generic gm : unknown subtype unknown
-- CHECK-NEXT: 165..171 1 to 2 : local
-- CHECK-NEXT: 165..166 1 : local
-- CHECK-NEXT: 170..171 2 : local
-- CHECK-NEXT: generic gc : global subtype local
-- CHECK-NEXT: 181..187 0 to 1 : local
-- CHECK-NEXT: 181..182 0 : local
-- CHECK-NEXT: 186..187 1 : local
-- CHECK-NEXT: 189..195 1 to 2 : local
-- CHECK-NEXT: 189..190 1 : local
-- CHECK-NEXT: 194..195 2 : local
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: constant lo : global subtype local
-- CHECK-NEXT: 251..257 st'low : global
-- CHECK-NEXT: constant hp : global subtype local
-- CHECK-NEXT: 286..301 st'pos(st'high) : global
-- CHECK-NEXT: 293..300 st'high : global
-- CHECK-NEXT: constant en : global subtype global
-- CHECK-NEXT: 329..342 e'simple_name : global
-- CHECK-NEXT: constant an : global subtype global
-- CHECK-NEXT: 370..383 a'simple_name : global
-- CHECK-NEXT: constant gl : global subtype local
-- CHECK-NEXT: 412..421 gm'length : global
-- CHECK-NEXT: 412..414 gm : unknown
-- CHECK-NEXT: constant gcl : local subtype local
-- CHECK-NEXT: 451..460 gc'length : local
-- CHECK-NEXT: 451..453 gc : global
-- CHECK-NEXT: work.pt package t.vhd
-- CHECK-NEXT: subtype st : subtype global
-- CHECK-NEXT: 41..53 0 ns to 1 ns : global
-- CHECK-NEXT: 41..45 0 ns : global
-- CHECK-NEXT: 49..53 1 ns : global
-- CHECK-NEXT: type m : subtype none
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package pt is
  subtype st is time range 0 ns to 1 ns;
  type m is array (natural range <>) of bit_vector;
end;
use work.pt.all;
entity e is
  generic (gm : m(open)(1 to 2); gc : m(0 to 1)(1 to 2));
end;
architecture a of e is
  constant lo : time := st'low;
  constant hp : integer := st'pos(st'high);
  constant en : string := e'simple_name;
  constant an : string := a'simple_name;
  constant gl : integer := gm'length;
  constant gcl : integer := gc'length;
begin
end;
