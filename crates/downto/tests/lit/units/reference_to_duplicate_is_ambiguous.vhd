-- A lookup into a duplicated name does not choose a target.
-- RUN: not downto units p.vhd q.vhd u.vhd 2>&1 | FileCheck %s
-- CHECK: work.u entity
-- CHECK-NOT: deps
-- CHECK: error[DT0201]
-- CHECK: error[DT0201]
-- CHECK: u.vhd:9..10: error[DT0203]: reference to ambiguous design unit work.p
-- FILE: p.vhd
package p is
end;
-- FILE: q.vhd
package p is
end;
-- FILE: u.vhd
use work.p.all;
entity u is
end;
