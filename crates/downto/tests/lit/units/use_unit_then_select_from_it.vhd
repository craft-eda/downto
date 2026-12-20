-- A unit made visible by a use clause can prefix a later use clause.
-- RUN: downto units util=p.vhd u.vhd | FileCheck %s
-- CHECK: work.u entity
-- CHECK-NEXT: deps util.p
-- FILE: p.vhd
package p is
end;
-- FILE: u.vhd
library util;
use util.p;
use p.all;
entity u is
end;
