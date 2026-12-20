-- The primary unit of an architecture must be an entity.
-- RUN: not downto units a.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package
-- CHECK-NEXT: arch rtl
-- CHECK: a.vhd:38..39: error[DT0204]: work.p is a package, expected an entity
-- FILE: a.vhd
package p is
end;
architecture rtl of p is
begin
end;
