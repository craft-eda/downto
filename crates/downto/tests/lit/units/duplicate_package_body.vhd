-- A package has at most one body.
-- RUN: not downto units p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package
-- CHECK-NEXT: body
-- CHECK: error[DT0201]: duplicate design unit work.p body
-- CHECK: error[DT0201]: duplicate design unit work.p body
-- FILE: p.vhd
package p is
end;
package body p is
end;
package body p is
end;
