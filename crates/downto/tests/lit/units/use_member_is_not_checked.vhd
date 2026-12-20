-- Use clauses resolve to the unit level only at this stage; members are not checked.
-- RUN: downto units p.vhd u.vhd | FileCheck %s
-- CHECK: work.u entity
-- CHECK-NEXT: deps work.p
-- FILE: p.vhd
package p is
end;
-- FILE: u.vhd
use work.p.no_such_member;
use work.p."+";
entity u is
end;
