-- A package body may use its own package.
-- RUN: downto units p.vhd | FileCheck %s
-- CHECK: work.p package
-- CHECK-NEXT: body
-- CHECK-NEXT: deps work.p
-- CHECK-NEXT: order work.p
-- CHECK-NEXT: order work.p body
-- FILE: p.vhd
package p is
end;
use work.p.all;
package body p is
end;
