-- A prefix made visible by two use clauses denotes neither unit.
-- RUN: not downto units l1=a.vhd l2=b.vhd top.vhd 2>&1 | FileCheck %s
-- CHECK: work.top entity
-- CHECK-NEXT: deps l1.p l2.p
-- CHECK: top.vhd:40..45: error[DT0203]: p is made visible by more than one use clause: l1.p, l2.p
-- CHECK-NEXT: top.vhd:23..24: note: l1.p is made visible here
-- CHECK-NEXT: top.vhd:33..34: note: l2.p is made visible here
-- FILE: a.vhd
package p is
end;
-- FILE: b.vhd
package p is
end;
-- FILE: top.vhd
library l1, l2;
use l1.p;
use l2.p;
use p.all;
entity top is
end;
