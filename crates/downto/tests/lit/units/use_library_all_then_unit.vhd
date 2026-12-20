-- After `use work.all`, a unit name of WORK can prefix a selected name.
-- RUN: downto units p.vhd u.vhd | FileCheck %s
-- CHECK: work.u entity
-- CHECK-NEXT: deps work.p
-- FILE: p.vhd
package p is
end;
-- FILE: u.vhd
use work.all;
use p.all;
entity u is
end;
