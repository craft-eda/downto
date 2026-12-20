-- A secondary unit inherits the context clause of its primary unit.
-- RUN: downto units util=p.vhd e.vhd | FileCheck %s
-- CHECK: work.e entity
-- CHECK-NEXT: deps util.p
-- CHECK-NEXT: arch rtl
-- CHECK-NEXT: deps util.q work.e
-- FILE: p.vhd
package p is
end;
package q is
end;
-- FILE: e.vhd
library util;
use util.p.all;
entity e is
end;
use util.q.all;
architecture rtl of e is
begin
end;
