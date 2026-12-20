-- The same unit made visible twice is one candidate.
-- RUN: downto units p.vhd top.vhd | FileCheck %s
-- CHECK: work.top entity
-- CHECK-NEXT: deps work.p
-- CHECK-NOT: error
-- FILE: p.vhd
package p is
end;
-- FILE: top.vhd
use work.p;
use work.all;
use p.all;
entity top is
end;
